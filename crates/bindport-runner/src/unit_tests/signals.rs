// SPDX-License-Identifier: MIT

use std::{io, os::unix::process::ExitStatusExt};

use crate::{RunnerError, spawn_child_on_port, tests::signal_forwarding_test_lock};

#[test]
fn dropping_a_waited_child_preserves_the_next_childs_signal_forwarding() {
    let _lock = signal_forwarding_test_lock();
    let short = [String::from("true")];
    let mut first = spawn_child_on_port(&short, 0, &[]).expect("spawn first child");
    assert!(first.wait().expect("wait for first child").success());

    let sleep = [String::from("sleep"), String::from("5")];
    let mut second = spawn_child_on_port(&sleep, 0, &[]).expect("spawn second child");
    drop(first);

    assert!(matches!(
        spawn_child_on_port(&short, 0, &[]),
        Err(RunnerError::SignalForwarding { source }) if source.kind() == io::ErrorKind::AlreadyExists
    ));
    assert_eq!(unsafe { libc::raise(libc::SIGTERM) }, 0);
    let status = second.wait().expect("wait for second child");
    assert_eq!(status.signal(), Some(libc::SIGTERM));
}
