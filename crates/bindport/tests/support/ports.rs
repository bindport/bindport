// SPDX-License-Identifier: MIT

use super::*;

// Below the ephemeral range on Linux and macOS, so the kernel cannot give a
// port to another socket after a test drops its guard. Also clear of BindPort's
// default range and dashboard port.
const TEST_PORTS: std::ops::Range<u32> = 20_000..27_000;

/// Listens on `size` contiguous ports that no other test in this process gets.
pub fn claim_ports(size: u16) -> Vec<TcpListener> {
    static CLAIMED: AtomicU32 = AtomicU32::new(0);

    let size = u32::from(size);
    let available = TEST_PORTS.end - TEST_PORTS.start;
    let process_offset = std::process::id().wrapping_mul(977) % available;
    for _ in 0..1_000 {
        let claimed = CLAIMED.fetch_add(size, Ordering::Relaxed);
        let start = TEST_PORTS.start + (process_offset + claimed) % available;
        if start + size > TEST_PORTS.end {
            continue;
        }
        let listeners = (start..start + size)
            .map_while(|port| {
                let port = u16::try_from(port).expect("test port");
                TcpListener::bind(("127.0.0.1", port)).ok()
            })
            .collect::<Vec<_>>();
        if listeners.len() == size as usize {
            return listeners;
        }
    }

    panic!("could not claim {size} contiguous loopback ports");
}

pub fn listener_port(listener: &TcpListener) -> u16 {
    listener.local_addr().expect("listener address").port()
}

pub fn guarded_port_range() -> (Vec<TcpListener>, u16, u16) {
    let listeners = claim_ports(8);
    let start = listener_port(&listeners[0]);
    let end = listener_port(&listeners[7]);
    (listeners, start, end)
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
        let listener = TcpListener::bind(("127.0.0.1", port)).expect("hold requested port");
        fs::write(held, "").expect("held marker");
        listener
    })
}
