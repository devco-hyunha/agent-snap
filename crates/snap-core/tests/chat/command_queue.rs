//! 커맨드 큐 시험. 들어온 순서 보관과 꺼내기, 개수 확인.

use snap_core::agent::chat::CommandKind;
use snap_core::agent::chat::CommandQueue;
use snap_core::agent::chat::SlashCommand;

/// 커맨드 하나 만들기.
fn command(kind: CommandKind, argument: &str) -> SlashCommand {
    SlashCommand {
        kind,
        argument: argument.to_owned(),
    }
}

#[test]
fn new_queue_is_empty() {
    let queue = CommandQueue::new();
    assert!(queue.is_empty(), "a new queue holds nothing");
    assert_eq!(queue.len(), 0, "the count starts at zero");
}

#[test]
fn push_keeps_arrival_order() {
    let mut queue = CommandQueue::new();
    queue.push(command(CommandKind::Compact, "첫 번째"));
    queue.push(command(CommandKind::Session, "sess-a"));

    let pending = queue.pending();
    assert_eq!(pending.len(), 2, "both commands wait");
    assert_eq!(
        pending[0].kind,
        CommandKind::Compact,
        "first arrival runs first"
    );
    assert_eq!(pending[1].argument, "sess-a", "the second waits behind it");
}

#[test]
fn pop_takes_the_oldest_command() {
    let mut queue = CommandQueue::new();
    queue.push(command(CommandKind::Compact, ""));
    queue.push(command(CommandKind::Session, "sess-a"));

    let first = queue.pop().expect("the oldest command pops");
    assert_eq!(
        first.kind,
        CommandKind::Compact,
        "pop takes the first arrival"
    );
    let second = queue.pop().expect("the next command pops");
    assert_eq!(
        second.kind,
        CommandKind::Session,
        "pop follows arrival order"
    );
    assert!(queue.is_empty(), "the queue empties after popping both");
}

#[test]
fn pop_on_empty_queue_is_none() {
    let mut queue = CommandQueue::new();
    assert!(queue.pop().is_none(), "nothing pops from an empty queue");
}
