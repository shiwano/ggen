use super::jobs::Jobs;
use crate::error::Error;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

#[cfg(test)]
mod tests;

#[derive(Default)]
pub(super) struct Transfers(Mutex<TransferCount>);

#[derive(Default)]
struct TransferCount {
    active: usize,
    started: u64,
    /// Transfers not yet accepted, which hold off closing but are not use.
    pending: usize,
    closed: bool,
}

pub(super) struct Transfer {
    transfers: Arc<Transfers>,
    accepted: bool,
}

impl Transfers {
    pub fn begin(self: &Arc<Self>) -> Result<Transfer, Error> {
        let mut count = self.0.lock().unwrap();
        if count.closed {
            return Err(Error::stopping());
        }
        count.pending += 1;
        Ok(Transfer {
            transfers: self.clone(),
            accepted: false,
        })
    }

    pub fn count(&self) -> (usize, u64) {
        let count = self.0.lock().unwrap();
        (count.active, count.started)
    }

    /// Refuses transfers from now on if none started after the `started`th and `stop` succeeds.
    fn close_if(&self, started: u64, stop: impl FnOnce() -> bool) -> bool {
        let mut count = self.0.lock().unwrap();
        count.closed = count.closed
            || (count.active == 0 && count.pending == 0 && count.started == started && stop());
        count.closed
    }
}

pub(super) struct Leases {
    ttl: Duration,
    state: Mutex<LeaseState>,
}

#[derive(Default)]
struct LeaseState {
    expiries: HashMap<String, Instant>,
    renewed: u64,
    closed: bool,
}

impl LeaseState {
    fn live(&mut self) -> usize {
        let now = Instant::now();
        self.expiries.retain(|_, expiry| *expiry > now);
        self.expiries.len()
    }
}

impl Leases {
    fn new(ttl: Duration) -> Self {
        Self {
            ttl,
            state: Default::default(),
        }
    }

    pub fn ttl(&self) -> Duration {
        self.ttl
    }

    pub fn renew(&self, id: &str) -> Result<(), Error> {
        let mut state = self.state.lock().unwrap();
        if state.closed {
            return Err(Error::stopping());
        }
        state.live();
        state
            .expiries
            .insert(id.to_owned(), Instant::now() + self.ttl);
        state.renewed += 1;
        Ok(())
    }

    pub fn release(&self, id: &str) {
        self.state.lock().unwrap().expiries.remove(id);
    }

    /// The live leases, and the number of renewals ever made.
    fn count(&self) -> (usize, u64) {
        let mut state = self.state.lock().unwrap();
        (state.live(), state.renewed)
    }

    /// Refuses leases from now on if none is live or renewed after the `renewed`th and `stop` succeeds.
    fn close_if(&self, renewed: u64, stop: impl FnOnce() -> bool) -> bool {
        let mut state = self.state.lock().unwrap();
        state.closed = state.closed || (state.live() == 0 && state.renewed == renewed && stop());
        state.closed
    }
}

impl Transfer {
    pub fn accept(mut self) -> Self {
        let mut count = self.transfers.0.lock().unwrap();
        count.pending -= 1;
        count.active += 1;
        count.started += 1;
        drop(count);
        self.accepted = true;
        self
    }
}

impl Drop for Transfer {
    fn drop(&mut self) {
        let mut count = self.transfers.0.lock().unwrap();
        if self.accepted {
            count.active -= 1;
        } else {
            count.pending -= 1;
        }
    }
}

/// How many jobs, transfers and leases there have been.
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Seen {
    submitted: u64,
    started: u64,
    renewed: u64,
}

/// What keeps the server in use.
pub struct Usage {
    pub(super) jobs: Arc<Jobs>,
    pub(super) transfers: Arc<Transfers>,
    pub(super) leases: Leases,
}

impl Usage {
    pub(super) fn new(jobs: Arc<Jobs>, lease_ttl: Duration) -> Self {
        Self {
            jobs,
            transfers: Arc::default(),
            leases: Leases::new(lease_ttl),
        }
    }

    /// Whether a job, a transfer or a lease is in progress, and how many there have been.
    fn activity(&self) -> (bool, Seen) {
        let (busy, submitted) = self.jobs.activity();
        let (transferring, started) = self.transfers.count();
        let (leased, renewed) = self.leases.count();
        let seen = Seen {
            submitted,
            started,
            renewed,
        };
        (busy || transferring > 0 || leased > 0, seen)
    }

    pub(super) fn seen(&self) -> Seen {
        self.activity().1
    }

    /// Stops unless something happened after `seen` or is still in use.
    pub(super) fn close_if_unused(&self, seen: Seen) -> bool {
        self.leases.close_if(seen.renewed, || {
            self.transfers
                .close_if(seen.started, || self.jobs.stop_if_idle(seen.submitted))
        })
    }
}

/// Tracks how long the server has gone unused, for `--exit-when-unused`.
#[derive(Default)]
pub struct Unused {
    since: Option<Instant>,
    seen: Seen,
}

impl Unused {
    /// Stops the server if it has been unused for at least `limit`.
    pub fn close_after(&mut self, limit: Duration, usage: &Usage) -> bool {
        self.for_at_least(limit, usage) && usage.close_if_unused(self.seen)
    }

    fn for_at_least(&mut self, limit: Duration, usage: &Usage) -> bool {
        let (active, seen) = usage.activity();
        if active || seen != self.seen {
            self.seen = seen;
            self.since = None;
            return false;
        }
        self.since.get_or_insert_with(Instant::now).elapsed() >= limit
    }
}
