use super::*;
use crate::error::Code;

fn context(ttl: Duration) -> (Context, std::thread::JoinHandle<()>) {
    let (jobs, worker) = Jobs::fake(Vec::new());
    let context = Context::new(Options {
        uploads: Uploads::with_limit(1024).unwrap(),
        jobs,
        backend: "cpu".into(),
        device: 0,
        api_key: None,
        loopback: true,
        max_job_bytes: 1024,
        lease_ttl: ttl,
        leasing: true,
        shutdown: Box::new(|| {}),
    });
    (context, worker)
}

#[test]
fn transfers_count_only_accepted_ones_but_a_pending_one_holds_off_closing() {
    let transfers = Arc::new(Transfers::default());
    let pending = transfers.begin().unwrap();
    assert_eq!(transfers.count(), (0, 0));
    assert!(!transfers.close_if(0, || true));

    let accepted = pending.accept();
    assert_eq!(transfers.count(), (1, 1));
    assert!(!transfers.close_if(1, || true));

    drop(accepted);
    assert_eq!(transfers.count(), (0, 1));
    drop(transfers.begin().unwrap());
    assert_eq!(transfers.count(), (0, 1));
    assert!(!transfers.close_if(0, || true));
    assert!(!transfers.close_if(1, || false));
    assert!(transfers.close_if(1, || true));
    assert_eq!(transfers.begin().err().unwrap().code, Code::ServerStopping);
}

#[test]
fn leases_hold_off_closing_until_released_or_expired() {
    let leases = Leases::new(Duration::from_secs(60));
    leases.renew("a").unwrap();
    leases.renew("a").unwrap();
    leases.renew("b").unwrap();
    assert_eq!(leases.count(), (2, 3));
    assert!(!leases.close_if(3, || true));

    leases.release("a");
    leases.release("b");
    assert_eq!(leases.count(), (0, 3));
    assert!(!leases.close_if(2, || true));
    assert!(!leases.close_if(3, || false));
    assert!(leases.close_if(3, || true));
    assert_eq!(leases.renew("a").unwrap_err().code, Code::ServerStopping);

    let expired = Leases::new(Duration::ZERO);
    expired.renew("a").unwrap();
    assert_eq!(expired.count(), (0, 1));
    assert!(expired.close_if(1, || true));
}

#[test]
fn unused_restarts_on_any_use() {
    let (context, worker) = context(Duration::from_secs(60));
    let mut unused = Unused::default();
    assert!(unused.for_at_least(Duration::ZERO, &context));
    assert!(!unused.for_at_least(Duration::from_secs(60), &context));

    let transfer = context.transfers.begin().unwrap().accept();
    assert!(!unused.for_at_least(Duration::ZERO, &context));
    drop(transfer);
    assert!(unused.for_at_least(Duration::ZERO, &context));

    context.leases.renew("a").unwrap();
    assert!(!unused.for_at_least(Duration::ZERO, &context));
    context.leases.release("a");
    assert!(unused.for_at_least(Duration::ZERO, &context));

    context.jobs.stop();
    worker.join().unwrap();
}

#[test]
fn unused_does_not_close_after_use_since_it_was_last_seen() {
    let (context, worker) = context(Duration::from_secs(60));
    let mut unused = Unused::default();
    assert!(unused.for_at_least(Duration::ZERO, &context));
    context.leases.renew("a").unwrap();
    context.leases.release("a");
    assert!(!context.close_if_unused(unused.seen));
    assert!(context.leases.renew("b").is_ok());

    context.leases.release("b");
    assert!(!unused.close_after(Duration::ZERO, &context));
    assert!(unused.close_after(Duration::ZERO, &context));
    assert!(context.transfers.begin().is_err());
    assert!(context.leases.renew("c").is_err());
    worker.join().unwrap();
}

#[tokio::test]
async fn a_response_left_unread_ends_its_transfer() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut client = std::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    io::Write::write_all(&mut client, b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
    let (stream, _) = listener.accept().await.unwrap();
    let transfers = Arc::new(Transfers::default());
    let service = service_fn(|_| {
        let transfer = transfers.begin().unwrap().accept();
        let size = 1 << 30;
        let body = super::stream(io::repeat(0).take(size), size, transfer);
        async { Ok::<_, Infallible>(Response::new(body)) }
    });
    let connection = Connection::new(stream, Duration::from_millis(100));
    let served = hyper::server::conn::http1::Builder::new()
        .serve_connection(TokioIo::new(connection), service);
    let ended = tokio::time::timeout(Duration::from_secs(30), served).await;
    assert!(ended.unwrap().is_err());
    assert_eq!(transfers.count(), (0, 1));
}
