// SPDX-License-Identifier: MIT

use super::*;

pub fn guarded_port_range() -> (Vec<TcpListener>, u16, u16) {
    const SIZE: u16 = 8;

    for _ in 0..1_000 {
        let first = TcpListener::bind(("127.0.0.1", 0)).expect("first port");
        let start = first.local_addr().expect("first address").port();
        let Some(end) = start.checked_add(SIZE - 1) else {
            continue;
        };
        let mut listeners = vec![first];
        for port in (start + 1)..=end {
            let Ok(listener) = TcpListener::bind(("127.0.0.1", port)) else {
                break;
            };
            listeners.push(listener);
        }
        if listeners.len() == usize::from(SIZE) {
            return (listeners, start, end);
        }
    }

    panic!("could not claim {SIZE} contiguous loopback ports");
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
