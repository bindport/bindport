// SPDX-License-Identifier: MIT

use super::*;

// Below the ephemeral range on Linux and macOS, so the kernel cannot give these
// ports to another socket. Also clear of BindPort's default range and dashboard
// port.
const TEST_PORTS: std::ops::Range<u32> = 20_000..27_000;

/// Picks `size` contiguous free ports that no other test in this process gets.
///
/// Never listens on them. On macOS a process spawned by another test can inherit
/// a new listener and keep its port busy after the listener is dropped here.
pub fn free_port_range(size: u16) -> (u16, u16) {
    static CLAIMED: AtomicU32 = AtomicU32::new(0);

    let size = u32::from(size);
    let available = TEST_PORTS.end - TEST_PORTS.start;
    let process_offset = std::process::id().wrapping_mul(977) % available;
    for _ in 0..1_000 {
        let claimed = CLAIMED.fetch_add(size, Ordering::Relaxed);
        let start = TEST_PORTS.start + (process_offset + claimed) % available;
        let end = start + size - 1;
        if end >= TEST_PORTS.end {
            continue;
        }
        let start = u16::try_from(start).expect("test port");
        let end = u16::try_from(end).expect("test port");
        if (start..=end).all(nothing_listens_on) {
            return (start, end);
        }
    }

    panic!("could not find {size} contiguous free loopback ports");
}

pub fn free_loopback_port() -> u16 {
    free_port_range(1).0
}

fn nothing_listens_on(port: u16) -> bool {
    TcpStream::connect(("127.0.0.1", port)).is_err() && TcpStream::connect(("::1", port)).is_err()
}

pub fn hold_port(port: u16) -> TcpListener {
    TcpListener::bind(("127.0.0.1", port)).expect("hold test port")
}

/// Returns a range whose first port is busy while the listener is held.
pub fn guarded_port_range() -> (TcpListener, u16, u16) {
    let (start, end) = free_port_range(8);
    (hold_port(start), start, end)
}

/// Waits for a child to write its port to `request`, then listens on that port
/// and creates `held`. The port stays taken until the returned handle is joined
/// and its listener dropped.
pub fn hold_port_named_in(request: &Path, held: &Path) -> thread::JoinHandle<TcpListener> {
    let (request, held) = (request.to_path_buf(), held.to_path_buf());
    thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(10);
        while !request.exists() {
            assert!(Instant::now() < deadline, "child never named a port");
            thread::sleep(Duration::from_millis(5));
        }
        let port = fs::read_to_string(&request)
            .expect("requested port")
            .parse::<u16>()
            .expect("port number");
        let listener = hold_port(port);
        fs::write(held, "").expect("held marker");
        listener
    })
}
