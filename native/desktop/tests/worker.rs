//! Worker behaviour: cancellation, stale replies and budgets.

use std::time::{Duration, Instant};

use iago_desktop::worker::{Reply, Request, Worker};
use iago_engine::Position;
use iago_engine::levels::get_level;

fn request(position: Position, level: u8, time_limit: Duration, slots: usize) -> Request {
    Request {
        token: 0,
        position,
        level: get_level(level),
        seed: 1234,
        time_limit,
        table_slots: slots,
    }
}

#[test]
fn a_reply_arrives_and_names_a_legal_move() {
    let position = Position::new(8).unwrap();
    let mut worker = Worker::new();
    let token = worker.start(request(position, 2, Duration::ZERO, 1 << 12));
    let reply: Reply = worker.wait().expect("a reply");
    assert_eq!(reply.token, token);
    let best = reply.best.expect("a legal move");
    assert!(position.play(best).is_ok());
    assert!(reply.nodes > 0);
    assert!(!worker.busy());
}

#[test]
fn a_new_request_cancels_the_old_one() {
    let mut worker = Worker::new();
    let slow = Position::new(10).unwrap();
    let fast = Position::new(6).unwrap();
    let first = worker.start(request(slow, 4, Duration::from_secs(30), 1 << 16));
    let second = worker.start(request(fast, 2, Duration::ZERO, 1 << 12));
    assert_ne!(first, second);
    let reply = worker.wait().expect("a reply");
    assert_eq!(
        reply.token, second,
        "a reply from the cancelled search must never be accepted"
    );
    let speed = reply.elapsed;
    assert!(
        speed < Duration::from_secs(5),
        "waited {speed:?} for the new request"
    );
}

#[test]
fn cancelling_leaves_the_worker_idle_immediately() {
    let mut worker = Worker::new();
    worker.start(request(
        Position::new(8).unwrap(),
        5,
        Duration::from_secs(30),
        1 << 16,
    ));
    assert!(worker.busy());
    let started = Instant::now();
    worker.cancel();
    assert!(!worker.busy());
    assert!(started.elapsed() < Duration::from_millis(500));
    assert_eq!(worker.poll(), None);
}

#[test]
fn the_wall_clock_budget_is_respected() {
    let mut worker = Worker::new();
    let started = Instant::now();
    worker.start(request(
        Position::new(8).unwrap(),
        5,
        Duration::from_millis(120),
        1 << 16,
    ));
    let reply = worker.wait().expect("a reply");
    let elapsed = started.elapsed();
    assert!(
        elapsed < Duration::from_secs(2),
        "a 120 ms budget took {elapsed:?}"
    );
    assert!(reply.interrupted);
}

#[test]
fn the_node_budget_is_respected() {
    let mut worker = Worker::new();
    let level = get_level(3);
    worker.start(request(
        Position::new(8).unwrap(),
        3,
        Duration::ZERO,
        1 << 14,
    ));
    let reply = worker.wait().expect("a reply");
    assert!(
        reply.nodes <= level.nodes,
        "visited {} nodes against a {} budget",
        reply.nodes,
        level.nodes
    );
}

#[test]
fn a_finished_game_needs_no_search() {
    let position = Position::from_bits(
        6,
        (1 << 18) - 1,
        ((1 << 18) - 1) << 18,
        iago_engine::Player::Black,
    )
    .unwrap();
    let mut worker = Worker::new();
    worker.start(request(position, 4, Duration::from_secs(1), 1024));
    let reply = worker.wait().expect("a reply");
    assert_eq!(reply.best, None);
    assert_eq!(reply.nodes, 0);
    assert!(reply.exact);
}
