# Rust TCP Server — Learning Summary: Nonblocking I/O, epoll and Linux TCP Buffers

## 1. TCP Server Fundamentals

We started by understanding how a TCP server works:

1. Create a socket.
2. Bind it to an IP address and port.
3. Listen for incoming connections.
4. Accept client connections.
5. Read and write data.
6. Close connections when clients disconnect.

We also explored the TCP connection lifecycle and the Linux connection backlog, including how pending connections accumulate when the server delays accepting them.

## 2. Blocking vs Nonblocking I/O

### Blocking I/O

In a blocking server, a read operation waits until data becomes available.

This creates a problem when handling multiple clients sequentially: one client can prevent the server from servicing others while its operation is blocked.

### Nonblocking I/O

We introduced nonblocking sockets using:

```rust
listener.set_nonblocking(true)?;
stream.set_nonblocking(true)?;
```

A nonblocking operation returns immediately instead of waiting.

If an operation cannot make progress, Rust reports:

```rust
io::ErrorKind::WouldBlock
```

At the Linux system-call level, this corresponds to `EAGAIN` or `EWOULDBLOCK`.

We also learned that:

- `read()` can return fewer bytes than requested.
- `write()` can write only part of the supplied buffer.
- `read()` returning `Ok(0)` indicates that the peer has closed its sending direction.
- Applications must track unsent bytes after partial writes.

## 3. Understanding epoll

We implemented a basic Linux epoll reactor using Rust and the `libc` crate.

The three important system calls are:

| System call | Purpose |
|---|---|
| `epoll_create1()` | Creates an epoll instance |
| `epoll_ctl()` | Adds, modifies or removes file descriptors |
| `epoll_wait()` | Waits for file descriptors to become ready |

Our implementation uses:

- `EPOLL_CTL_ADD` to register a socket.
- `EPOLL_CTL_MOD` to modify its event interests.
- `EPOLL_CTL_DEL` to unregister a socket.
- `EPOLLIN` to monitor read readiness.
- `EPOLLOUT` to monitor write readiness.

The reactor waits for events and dispatches them to the appropriate client using the file descriptor stored in `epoll_event.u64`.

We also learned that `epoll_wait()` returns the number of ready events, not the number of bytes available.

## 4. EPOLLIN vs EPOLLOUT

### EPOLLIN

Indicates that a socket is readable.

It can indicate:

- Incoming data is available.
- The peer has closed its sending direction.
- An error or other condition needs to be handled.

A subsequent `read()` determines what actually happened.

### EPOLLOUT

Indicates that a socket is writable, meaning the kernel can currently accept some outgoing data without blocking.

It does not mean that all data has been transmitted or delivered to the client.

A TCP socket is often writable, which is why applications typically monitor EPOLLOUT only when they have pending outgoing data that could not previously be sent.

## 5. Understanding the EPOLLOUT Lifecycle

We successfully reproduced the EPOLLOUT case without modifying our Rust server.

We used a Python client that:

1. Sends a large payload (64 MB).
2. Does not read the echoed response for 10 seconds.
3. Starts reading after the delay.

This creates TCP backpressure.

The observed sequence in `strace` was:

### Step 1: Server cannot write more data

A nonblocking `write()` eventually returns `EAGAIN`.

### Step 2: Register EPOLLOUT

```text
epoll_ctl(3, EPOLL_CTL_MOD, 5,
          {events=EPOLLIN|EPOLLOUT, ...}) = 0
```

The server still has pending outgoing data, so it enables writable-event monitoring.

### Step 3: Kernel reports writable readiness

```text
epoll_wait(3, [{events=EPOLLOUT, ...}], 10, -1) = 1
```

The kernel notifies the application that the socket can accept more outgoing data.

### Step 4: Server resumes writing

```text
sendto(5, ..., 65277952, MSG_NOSIGNAL, NULL, 0) = 784384
```

The server successfully sends more data.

This demonstrated the complete writable-readiness lifecycle:

**write() → EAGAIN → EPOLLOUT registration → epoll notification → write() retry**

An important distinction we learned: a positive partial write does not automatically trigger EPOLLOUT. The application can immediately retry the remaining bytes. EPOLLOUT becomes useful when a write cannot make progress and returns EAGAIN.

## 6. Kernel Space vs User Space

We established that epoll readiness is determined by the kernel.

### User space

Our Rust application:

- Calls `read()` and `write()`.
- Receives `WouldBlock`.
- Registers event interests using `epoll_ctl()`.
- Waits using `epoll_wait()`.
- Retries operations when notified.

### Kernel space

Linux manages:

- TCP send and receive buffers.
- TCP flow control.
- Socket state.
- Socket readiness.
- Epoll event notification.

The application does not continuously inspect the kernel's TCP buffers. The kernel tracks readiness and notifies the application.

## 7. Inspecting TCP Buffers Using ss

We used:

```bash
ss -tinm '( sport = :8080 )'
```

This helped us inspect the TCP connection and its kernel socket-memory accounting.

Our observed output included:

```text
Recv-Q: 0
Send-Q: 1826816

skmem:(r0,rb131072,t0,tb2626560,f3584,w2626048,o0,bl0,d0)
```

Important fields:

| Field | Meaning |
|---|---|
| Recv-Q | Received data waiting to be read by the application |
| Send-Q | Data sent but not yet acknowledged by the remote TCP stack |
| rb | Receive-buffer memory limit |
| tb | Socket write-memory limit/accounting field |
| r | Receive memory allocated |
| w | Write memory allocated/charged |

We also learned that `Send-Q`, `notsent` and `skmem.w` represent different measurements.

## 8. Linux TCP Memory Configuration

We inspected Linux TCP configuration using `/proc/sys` and `sysctl`.

### tcp_rmem

```text
4096 131072 6291456
```

Controls TCP receive-buffer autotuning:

- Minimum: 4 KB
- Default: 128 KB
- Maximum: 6 MB

### tcp_wmem

```text
4096 16384 4194304
```

Controls TCP send-buffer autotuning:

- Minimum: 4 KB
- Default: 16 KB
- Maximum: 4 MB

### tcp_mem

```text
93903 125206 187806
```

Controls system-wide TCP memory pressure thresholds. These values are measured in memory pages, not bytes.

### wmem_max

```text
net.core.wmem_max = 212992
```

This controls the maximum send-buffer size requested through `SO_SNDBUF`. It is distinct from the TCP autotuning limits.

### tcp_moderate_rcvbuf

```text
net.ipv4.tcp_moderate_rcvbuf = 1
```

Indicates that TCP receive-buffer autotuning is enabled.

We learned that Linux dynamically manages TCP buffers and that per-socket memory accounting can differ from the configured defaults and limits.

## 9. Tools Used During Investigation

| Tool | What we used it for |
|---|---|
| `ss -lnt` | Inspect listening sockets and connection queues |
| `ss -tinm` | Inspect TCP state and socket memory |
| `strace` | Trace system calls and epoll events |
| `sysctl` | Inspect kernel networking configuration |
| `/proc/sys/net/ipv4/` | Inspect TCP memory settings |
| Python sockets | Generate controlled TCP traffic and backpressure |

## 10. Key Takeaways

1. Nonblocking I/O allows an application to avoid waiting on individual socket operations.
2. epoll provides readiness notifications for registered file descriptors.
3. EPOLLIN and EPOLLOUT represent readiness, not operation completion.
4. Partial writes are normal in TCP.
5. EAGAIN indicates that an operation cannot currently make progress.
6. EPOLLOUT allows an application to resume pending writes when the socket becomes writable.
7. TCP flow control and socket buffers are managed by the Linux kernel.
8. `ss` and `strace` provide complementary views of kernel networking behavior.

## 11. Next Learning Topics

The next stages of the Type Racer server project are:

- Level-triggered vs edge-triggered epoll.
- EPOLLERR, EPOLLHUP and EPOLLRDHUP.
- TCP half-close and graceful disconnection.
- Backpressure and bounded application output queues.
- Handling multiple clients efficiently.
- Broadcasting messages to clients in a room.
- TCP message framing and application-level protocols.
- Synchronizing a four-player Type Racer session.

**Overall objective:** Understand how Linux networking works at the system-call and kernel level before introducing higher-level asynchronous frameworks such as Tokio.