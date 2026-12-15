# Codelab: your first safe QNX service in Rust

You will build a tiny echo service, break it on purpose, and see how
`qnx-safe` stops the classic message-passing bug. About 20 minutes.

**You need:** Rust (stable) on any OS. A QNX 8.0 target is optional (Step 6).

## Step 1. Get the code

```sh
git clone https://github.com/shahriarsharif406/qnx-safe-rs
cd qnx-safe-rs
cargo test
```

Seven tests pass. They run on a mock that behaves like QNX IPC.

## Step 2. How QNX message passing works (1 minute)

* A **server** creates a *channel* and calls `receive`.
* A **client** *connects* to it and calls `send`. `send` **blocks** until the
  server answers with `reply`.
* A **pulse** is a tiny message that never blocks the sender.

## Step 3. Run the echo service

```sh
cargo run --example echo
```

Open `examples/echo.rs`. The server loop is a `match` on `Event`: a
`Request` gets a reply, a `Pulse` with code 1 stops the server.

## Step 4. See the classic bug get caught

In C, a server that forgets to reply leaves its client blocked forever.
Read the test that models exactly that, then run it:

```sh
cargo test dropping_request_releases_client_with_eio -- --nocapture
```

The server receives a request and drops it without replying. The client does
not hang: its `send` returns `-5` (`-EIO`). `Request` answers automatically
when it is dropped. In `examples/echo.rs` the client also prints a message
whenever the status is negative, so try making the server skip its reply and
watch the client carry on.

## Step 5. Write your own test

Add to `tests/roundtrip.rs`:

```rust
#[test]
fn my_first_test() {
    let be = Arc::new(MockBackend::new());
    let ch = Channel::create(&be).unwrap();
    let conn = ch.connect().unwrap();
    conn.send_pulse(10, 7, 99).unwrap();
    let mut buf = [0u8; 8];
    match ch.receive(&mut buf).unwrap() {
        Event::Pulse(p) => assert_eq!((p.code, p.value), (7, 99)),
        _ => panic!(),
    };
}
```

## Step 6. Run it on real QNX 8.0

Follow "Verify on QNX" in the README (`scripts/04-build-run-qnx.sh`, then
`scripts/05-run-qemu.sh`, then `/bin/echo_demo` inside QNX). The same `echo`
example runs unchanged: `DefaultBackend` is the mock on your laptop and the
real kernel on QNX. On QNX 8.0.0 (x86_64, QEMU) it prints:

```
client: "hello qnx" -> "HELLO QNX"
client: "safe rust" -> "SAFE RUST"
client: "message passing" -> "MESSAGE PASSING"
server: stop pulse received
```

## What you learned

Message passing is synchronous, replies are mandatory, and a good wrapper can
enforce both at compile time and on drop.
