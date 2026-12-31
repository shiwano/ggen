use super::*;
use crate::error::Code;

fn usage(lease_ttl: Duration) -> (Usage, std::thread::JoinHandle<()>) {
    let (jobs, worker) = Jobs::fake(Vec::new());
    (Usage::new(jobs, lease_ttl), worker)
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
    let (usage, worker) = usage(Duration::from_secs(60));
    let mut unused = Unused::default();
    assert!(unused.for_at_least(Duration::ZERO, &usage));
    assert!(!unused.for_at_least(Duration::from_secs(60), &usage));

    let transfer = usage.transfers.begin().unwrap().accept();
    assert!(!unused.for_at_least(Duration::ZERO, &usage));
    drop(transfer);
    assert!(unused.for_at_least(Duration::ZERO, &usage));

    usage.leases.renew("a").unwrap();
    assert!(!unused.for_at_least(Duration::ZERO, &usage));
    usage.leases.release("a");
    assert!(unused.for_at_least(Duration::ZERO, &usage));

    usage.jobs.stop();
    worker.join().unwrap();
}

#[test]
fn unused_does_not_close_after_use_since_it_was_last_seen() {
    let (usage, worker) = usage(Duration::from_secs(60));
    let mut unused = Unused::default();
    assert!(unused.for_at_least(Duration::ZERO, &usage));
    usage.leases.renew("a").unwrap();
    usage.leases.release("a");
    assert!(!usage.close_if_unused(unused.seen));
    assert!(usage.leases.renew("b").is_ok());

    usage.leases.release("b");
    assert!(!unused.close_after(Duration::ZERO, &usage));
    assert!(unused.close_after(Duration::ZERO, &usage));
    assert!(usage.transfers.begin().is_err());
    assert!(usage.leases.renew("c").is_err());
    worker.join().unwrap();
}
