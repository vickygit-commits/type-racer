# Epoll Echo Server: Progress Summary

A summary of what has been covered so far for the Rust non-blocking TCP echo server built on Linux `epoll`.

## 1. `server.rs`

- The `Client` and `Server` structs, with a `HashMap` keyed by raw fd.
- `accept_connections` drains all pending connections.
- `handle_client_event` does read, echo, write, cleanup, then updates the epoll interests.

## 2. `reactor.rs`

- The thin `epoll` wrapper: `new`, `register`, `modify`, `unregister`, `wait` and `Drop`.
- Correction to the first explanation: it runs in **level-triggered** mode, since `EPOLLET` is never set.
- Thirteen scenarios walked through:
  - startup
  - new client
  - small and large messages
  - a slow reader
  - EOF
  - RST
  - half-close
  - many clients
  - stale events
  - `EINTR`
  - `epoll_ctl` failures
  - shutdown

## 3. `main.rs`

- The event loop and dispatcher, which already handles `EINTR`.
- Remaining weak spot: `?` on per-client errors can kill the whole server.

## 4. Flow charts

- The main loop.
- The `handle_client_event` internals.
- The slow-reader `EPOLLOUT` cycle.

## Suggested fixes (none applied yet)

1. Log and continue on per-client or per-accept errors instead of exiting.
2. Remove the client from the map before `unregister`, and don't fail if `unregister` fails.
3. Use a larger events array (64 or 256 instead of 10).
4. Check `EPOLLERR | EPOLLHUP` explicitly.
5. Cap `outgoing` so a client that never reads can't grow memory without limit.

## Possible next steps

- Write hardened versions of all three files with the fixes above.
- Switch to edge-triggered mode and show what changes.
- Add tests, such as a Rust client that checks echo, large payloads and disconnects.
- Add backpressure, so the server stops reading when the buffer is full.
