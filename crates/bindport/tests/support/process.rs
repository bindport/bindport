// SPDX-License-Identifier: MIT

use super::*;
#[cfg(unix)]
use std::{io::ErrorKind, os::fd::AsRawFd, process::Output};

#[cfg(unix)]
pub fn send_signal(pid: u32, signal: libc::c_int) {
    let result = unsafe { libc::kill(pid as libc::pid_t, signal) };
    assert_eq!(result, 0, "send signal to process {pid}");
}

#[cfg(unix)]
pub fn write_executable(path: &Path, contents: &str) {
    use std::os::unix::fs::PermissionsExt;

    fs::write(path, contents).expect("write executable fixture");
    let mut permissions = fs::metadata(path)
        .expect("executable fixture metadata")
        .permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).expect("mark executable fixture");
}

#[cfg(unix)]
pub fn prepend_path(path: &Path) -> String {
    let existing_path = std::env::var_os("PATH").unwrap_or_default();

    format!("{}:{}", path.display(), existing_path.to_string_lossy())
}

pub fn wait_for_child(child: &mut Child, timeout: Duration) -> Option<ExitStatus> {
    let deadline = Instant::now() + timeout;

    loop {
        if let Some(status) = child.try_wait().expect("poll child status") {
            return Some(status);
        }

        if Instant::now() >= deadline {
            return None;
        }

        thread::sleep(Duration::from_millis(25));
    }
}

/// Collects what an exited child wrote, without waiting for its pipes to close.
///
/// On macOS a background process spawned by another test can inherit the pipes
/// and keep them open, so waiting for end of file can hang.
#[cfg(unix)]
pub fn exited_child_output(child: &mut Child, status: ExitStatus) -> Output {
    fn drain(pipe: Option<impl Read + AsRawFd>) -> Vec<u8> {
        let mut bytes = Vec::new();
        let Some(mut pipe) = pipe else {
            return bytes;
        };
        // SAFETY: `pipe` owns this descriptor for both calls.
        let result = unsafe {
            let flags = libc::fcntl(pipe.as_raw_fd(), libc::F_GETFL);
            libc::fcntl(pipe.as_raw_fd(), libc::F_SETFL, flags | libc::O_NONBLOCK)
        };
        assert_eq!(result, 0, "make child pipe nonblocking");
        match pipe.read_to_end(&mut bytes) {
            Err(error) if error.kind() != ErrorKind::WouldBlock => {
                panic!("read child output: {error}");
            }
            _ => bytes,
        }
    }

    Output {
        status,
        stdout: drain(child.stdout.take()),
        stderr: drain(child.stderr.take()),
    }
}

/// Runs a command that leaves a background process behind.
#[cfg(unix)]
pub fn output_of_starter(command: &mut Command) -> Output {
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn starter command");
    let Some(status) = wait_for_child(&mut child, Duration::from_secs(10)) else {
        let _ = child.kill();
        let _ = child.wait();
        panic!("starter command timed out");
    };
    exited_child_output(&mut child, status)
}
