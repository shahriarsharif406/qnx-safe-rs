# qnx-safe

**Safe Rust for QNX message passing.** QNX is built on one idea: processes talk
by sending messages. The C API for it (`MsgSend`, `MsgReceive`, `MsgReply`) is
powerful, but a forgotten reply freezes the client, and raw pointers and ids
leak or dangle. `qnx-safe` makes the common mistakes impossible to write.

```rust
let be = Arc::new(DefaultBackend::default());
let channel = Channel::create(&be)?;      // destroyed on drop
let conn = channel.connect()?;            // detached on drop

// server
match channel.receive(&mut buf)? {
    Event::Request(req) => req.reply(0, b"pong")?,   // dropped unanswered => client gets -EIO, never hangs
    Event::Pulse(p) => { /* async notification */ }
}
// client
let status = conn.send(b"ping", &mut reply)?;
```

| Problem in C | What `qnx-safe` does |
|---|---|
| Server forgets `MsgReply`, client blocks forever | `Request` replies `-EIO` on drop |
| Leaked / reused channel and connection ids | `Channel` and `Connection` clean up on drop |
| Pointer + length mismatches | Slices only; lengths come from the slice |
| Can only test on a QNX box | `MockBackend` has the same blocking semantics, so tests run anywhere |

## Status (honest)

| Part | State |
|---|---|
| Safe API + mock backend | Done. 7 tests pass on Linux (`cargo test`) |
| `src/qnx.rs` (real kernel calls) | Cross-compiled with QNX SDP 8.0 `qcc`; **runs on QNX 8.0** |
| Run on QNX 8.0 in QEMU | **Verified**: `echo` demo (channel, MsgSend/Receive/Reply, pulse) on QNX 8.0.0 x86_64 under QEMU/KVM. Run `bash scripts/04-build-run-qnx.sh`, then `bash scripts/05-run-qemu.sh`, then `/bin/echo_demo` |

## Target and toolchain

* **QNX version:** QNX OS 8.0 (SDP 8.0)
* **Rust targets:** `x86_64-pc-nto-qnx800` (QEMU) and `aarch64-unknown-nto-qnx800` (Tier 3: pinned Rust 1.97.0 with `RUSTC_BOOTSTRAP=1` + `-Zbuild-std`)
* **Linker:** `qcc` from SDP 8.0 on a Linux host (Ubuntu 22.04/24.04; a GitHub Codespace works)
* **Host tests:** stable Rust, any OS

## Run it on your machine

```sh
cargo test
cargo run --example echo
```

## Verify on QNX (scripts in `scripts/`)

```sh
bash scripts/01-install-sdp.sh     # QNX Software Center + SDP 8.0 (free non-commercial license)
bash scripts/02-smoke-test.sh      # qcc hello world for QNX 8.0 x86_64
bash scripts/03-check-rust-qnx.sh  # type-check src/qnx.rs for both QNX targets (no SDP needed)
bash scripts/04-build-run-qnx.sh   # cross-build the echo demo into a QEMU image
bash scripts/05-run-qemu.sh        # boots QNX 8.0 in QEMU; inside QNX run: /bin/echo_demo
```

## Layout

* `src/lib.rs` safe API: `Channel`, `Connection`, `Request`, `Event`
* `src/backend.rs` the small trait both backends implement
* `src/mock.rs` host backend, `src/qnx.rs` real QNX backend (`target_os = "nto"`)
* `examples/echo.rs` server + client + pulse, identical on host and QNX
* `docs/CODELAB.md` step-by-step tutorial

## License

MIT. QNX SDP is separately licensed by BlackBerry QNX; it is not included here.
