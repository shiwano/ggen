/// The fraction of `running`: each new stage or sample pass of a work counter
/// starts a segment, the first from 0 to 0.8 and each later one halfway from
/// where it starts to 1.
#[derive(Default)]
pub(super) struct Segments {
    segment: Option<Segment>,
    value: Option<f64>,
}

struct Segment {
    stage: String,
    start: f64,
    end: f64,
    advanced: bool,
}

impl Segments {
    /// Returns whether the fraction changed, and a log line when a segment began.
    pub fn update(&mut self, stage: &str, completed: i64, total: i64) -> (bool, Option<String>) {
        if total <= 0 {
            return (false, None);
        }
        let (start, end) = match &self.segment {
            None => (0.0, 0.8),
            Some(segment) if segment.advanced => {
                let start = self.value.unwrap_or(0.0);
                (start, start + (1.0 - start) / 2.0)
            }
            Some(segment) => (segment.start, segment.end),
        };
        let began = self
            .segment
            .as_ref()
            .is_none_or(|segment| segment.stage != stage);
        let line = began.then(|| format!("Progress segment {stage} from {start:.3} to {end:.3}\n"));
        let segment = match &mut self.segment {
            Some(segment) if !began => segment,
            segment => segment.insert(Segment {
                stage: stage.into(),
                start,
                end,
                advanced: false,
            }),
        };
        if completed <= 0 {
            return (false, line);
        }
        segment.advanced = true;
        let ratio = (completed as f64 / total as f64).min(1.0);
        let fraction = segment.start + (segment.end - segment.start) * ratio;
        if self.value.is_some_and(|value| value >= fraction) {
            return (false, line);
        }
        self.value = Some(fraction);
        (true, line)
    }

    pub fn fraction(&self) -> Option<f64> {
        self.value
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Count {
    pub done: u64,
    pub total: Option<u64>,
}

/// The fraction of bytes downloaded or hashed across files.
pub(super) struct Bytes {
    files: Vec<Count>,
    waiting: bool,
    value: Option<f64>,
    floor: f64,
}

impl Bytes {
    pub fn new(files: Vec<Count>) -> Self {
        let mut bytes = Self {
            files,
            waiting: false,
            value: None,
            floor: 0.0,
        };
        bytes.refresh();
        bytes
    }

    /// Records `done` bytes of file `index`, and its size when given.
    pub fn count(&mut self, index: usize, done: u64, total: Option<u64>) -> bool {
        self.waiting = false;
        if let Some(file) = self.files.get_mut(index) {
            file.done = done;
            if total.is_some() {
                file.total = total;
            }
        }
        self.refresh()
    }

    /// Records the size of file `index` unless it is known.
    pub fn size(&mut self, index: usize, total: u64) -> bool {
        if let Some(file) = self.files.get_mut(index)
            && file.total.is_none()
        {
            file.total = Some(total);
        }
        self.refresh()
    }

    pub fn wait(&mut self) -> bool {
        self.waiting = true;
        self.refresh()
    }

    fn refresh(&mut self) -> bool {
        let before = self.value;
        let total: Option<u128> = self
            .files
            .iter()
            .map(|file| file.total.map(u128::from))
            .sum();
        self.value = match total {
            Some(total) if total > 0 && !self.waiting => {
                let done: u128 = self
                    .files
                    .iter()
                    .map(|file| u128::from(file.done.min(file.total.unwrap_or(0))))
                    .sum();
                let fraction = (done as f64 / total as f64).max(self.floor);
                self.floor = fraction;
                Some(fraction)
            }
            _ => None,
        };
        self.value != before
    }

    pub fn fraction(&self) -> Option<f64> {
        self.value
    }
}

#[cfg(test)]
fn run(events: &[(&str, i64, i64)]) -> Vec<Option<f64>> {
    let mut segments = Segments::default();
    events
        .iter()
        .map(|&(stage, completed, total)| {
            segments.update(stage, completed, total);
            segments.fraction().map(|f| (f * 1000.0).round() / 1000.0)
        })
        .collect()
}

#[test]
fn the_first_segment_reaches_0_8_and_each_later_one_halves_the_rest() {
    assert_eq!(
        run(&[
            ("sampling#1", 0, 8),
            ("sampling#1", 4, 8),
            ("sampling#1", 8, 8),
            ("encode", 1, 2),
            ("encode", 2, 2),
            ("sampling#2", 2, 2),
        ]),
        [
            None,
            Some(0.4),
            Some(0.8),
            Some(0.85),
            Some(0.9),
            Some(0.95)
        ]
    );
}

#[test]
fn counters_without_a_total_are_ignored() {
    assert_eq!(
        run(&[
            ("loading", 3, 0),
            ("sampling#1", 1, 2),
            ("vae_decode", 0, 0)
        ]),
        [None, Some(0.4), Some(0.4)]
    );
}

#[test]
fn a_segment_that_never_advanced_is_not_counted() {
    assert_eq!(
        run(&[
            ("encode", 0, 1),
            ("sampling#1", 1, 4),
            ("encode", 0, 1),
            ("x", 2, 2)
        ]),
        [None, Some(0.2), Some(0.2), Some(0.6)]
    );
}

#[test]
fn the_fraction_never_decreases_within_a_segment() {
    assert_eq!(
        run(&[("sample", 3, 4), ("sample", 1, 4), ("sample", 9, 4)]),
        [Some(0.6), Some(0.6), Some(0.8)]
    );
}

#[test]
fn bytes_are_unknown_until_every_size_is_known() {
    let unknown = Count {
        done: 0,
        total: None,
    };
    let present = Count {
        done: 60,
        total: Some(60),
    };
    let mut bytes = Bytes::new(vec![present, unknown]);
    assert_eq!(bytes.fraction(), None);
    assert!(bytes.size(1, 40));
    assert_eq!(bytes.fraction(), Some(0.6));
    assert!(bytes.count(1, 20, None));
    assert_eq!(bytes.fraction(), Some(0.8));
    assert!(!bytes.size(1, 1000));
    assert!(bytes.wait());
    assert_eq!(bytes.fraction(), None);
    assert!(bytes.count(1, 0, Some(40)));
    assert_eq!(bytes.fraction(), Some(0.8));
    assert!(bytes.count(1, 40, None));
    assert_eq!(bytes.fraction(), Some(1.0));
}
