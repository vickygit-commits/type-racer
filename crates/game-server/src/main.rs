mod reactor;
mod server;
use std::io;
fn main() -> io::Result<()> {
    let reactor = reactor::Reactor::new()?;
    let mut server = server::Server::new("0.0.0.0:8080")?;
    server.register(&reactor)?;

    println!("Server listening on 0.0.0.0:8080");
    let mut events: [libc::epoll_event; 10] = unsafe {std::mem::zeroed() };
    loop {
        let count = match reactor.wait(&mut events) {
            Ok(count) => count,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {
                continue;
            }
            Err(e) => return Err(e),
        };

        for i in 0..count {
            let ready_fd = events[i].u64 as i32;
            let flags = events[i].events;
            if ready_fd == server.listener_fd() {
                server.accept_connections(&reactor)?;
            }
            else {
                server.handle_client_event(ready_fd, flags, &reactor)?;
            }
        }
    }
}