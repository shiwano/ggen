use crate::signals;
use ggen::{
    error::Error,
    runpod::{Instance, Lease, PodRelay, Runpod, Spec},
    stdio,
};
use serde_json::json;
use std::{
    io::{self, Read, Write},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

const GRACE_PERIOD: Duration = Duration::from_secs(30);

/// The lease of a session on its Pod, renewed until it is released.
struct PodLease {
    runpod: Runpod,
    instance: Instance,
    held: Arc<Mutex<bool>>,
}

impl PodLease {
    fn keep(runpod: Runpod, instance: Instance) -> Self {
        let held = Arc::new(Mutex::new(true));
        let lease = Self {
            runpod: runpod.clone(),
            instance: instance.clone(),
            held: held.clone(),
        };
        std::thread::spawn(move || {
            let mut every = instance.renew_every;
            loop {
                let next = Instant::now() + every;
                while Instant::now() < next {
                    std::thread::sleep(Duration::from_millis(100));
                    if !*held.lock().unwrap() {
                        return;
                    }
                }
                let held = held.lock().unwrap();
                if !*held {
                    return;
                }
                if let Lease::Held(renew_every) = runpod.lease(&instance) {
                    every = renew_every;
                }
            }
        });
        lease
    }

    /// Terminates the Pod unless another session uses it, once a renewal in
    /// progress has ended.
    fn release(self) -> Result<(), Error> {
        *self.held.lock().unwrap() = false;
        self.runpod.release(&self.instance)
    }
}

/// Exits with 1 if the session's jobs are not cancelled and the Pod released
/// within the grace period, so that the caller stops it.
fn exit_after_grace_period() {
    std::thread::spawn(|| {
        std::thread::sleep(GRACE_PERIOD);
        signals::exit_now(1);
    });
}

/// An input, read from now on so that its end is seen before the session runs.
struct EarlyInput {
    chunks: mpsc::Receiver<Vec<u8>>,
    chunk: io::Cursor<Vec<u8>>,
}

impl EarlyInput {
    fn start(mut input: impl Read + Send + 'static, ended: Arc<AtomicBool>) -> Self {
        let (send, chunks) = mpsc::channel();
        std::thread::spawn(move || {
            let mut buffer = vec![0; 64 << 10];
            loop {
                match input.read(&mut buffer) {
                    Ok(0) | Err(_) => break,
                    Ok(read) => {
                        if send.send(buffer[..read].to_vec()).is_err() {
                            break;
                        }
                    }
                }
            }
            ended.store(true, Ordering::Release);
        });
        Self {
            chunks,
            chunk: io::Cursor::default(),
        }
    }
}

impl Read for EarlyInput {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        loop {
            let read = self.chunk.read(buffer)?;
            if read > 0 || buffer.is_empty() {
                return Ok(read);
            }
            match self.chunks.recv() {
                Ok(chunk) => self.chunk = io::Cursor::new(chunk),
                Err(_) => return Ok(0),
            }
        }
    }
}

pub fn session(
    spec: &Spec,
    mut options: stdio::Options,
    output: Box<dyn Write + Send>,
    stopped: impl Fn() -> bool + Send + Sync + 'static,
) -> i32 {
    let fail = |error: Error| {
        let event = error.event();
        let _ = writeln!(io::stdout(), "{event}");
        1
    };
    let runpod = match Runpod::from_env() {
        Ok(runpod) => runpod,
        Err(error) => return fail(error),
    };
    let ended = Arc::new(AtomicBool::new(false));
    let input = io::BufReader::new(EarlyInput::start(io::stdin(), ended.clone()));
    let started = Instant::now();
    let mut report = |status: &str| {
        let event = json!({"type": "provision", "name": spec.name, "status": status,
            "elapsedMs": started.elapsed().as_millis() as u64});
        if writeln!(io::stdout(), "{event}").is_err() {
            ended.store(true, Ordering::Release);
        }
    };
    let ended_or_stopped = || ended.load(Ordering::Acquire) || stopped();
    let instance = match runpod.start(spec, &mut report, &ended_or_stopped) {
        Ok(instance) => instance,
        Err(error) => return fail(error),
    };
    let relay = PodRelay::new(
        stdio::Relay::new(&instance.url, Some(instance.key.clone())),
        runpod.clone(),
        instance.id.clone(),
    );
    let lease = PodLease::keep(runpod, instance);
    options.on_close = exit_after_grace_period;
    let status = stdio::run(relay, options, input, output, stopped);
    match lease.release() {
        Ok(()) => status,
        Err(error) => {
            eprintln!("{error}");
            1
        }
    }
}

#[test]
fn early_input_sees_the_end_before_the_input_is_read() {
    let (input, mut writer) = io::pipe().unwrap();
    let ended = Arc::new(AtomicBool::new(false));
    let mut early = EarlyInput::start(input, ended.clone());
    writer.write_all(b"first ").unwrap();
    let mut start = [0; 3];
    early.read_exact(&mut start).unwrap();
    assert_eq!(&start, b"fir");
    assert!(!ended.load(Ordering::Acquire));

    writer.write_all(&[b'x'; 100_000]).unwrap();
    drop(writer);
    let deadline = Instant::now() + Duration::from_secs(10);
    while !ended.load(Ordering::Acquire) {
        assert!(Instant::now() < deadline, "the end was not seen");
        std::thread::sleep(Duration::from_millis(1));
    }
    let mut rest = Vec::new();
    early.read_to_end(&mut rest).unwrap();
    assert_eq!(&rest[..3], b"st ");
    assert_eq!(rest.len(), 100_003);
}
