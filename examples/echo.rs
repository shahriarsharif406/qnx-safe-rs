//! Echo service: the server upper-cases what the client sends, then the
//! client tells it to stop with a pulse.
//!
//! Runs unchanged on the host (mock backend) and on QNX (real kernel IPC).

use qnx_safe::{Channel, DefaultBackend, Event};
use std::sync::Arc;
use std::thread;

const PULSE_STOP: i8 = 1;

fn main() -> qnx_safe::Result<()> {
    let be = Arc::new(DefaultBackend::default());
    let channel = Channel::create(&be)?;
    let conn = channel.connect()?;

    let server = thread::spawn(move || -> qnx_safe::Result<()> {
        let mut buf = [0u8; 256];
        loop {
            match channel.receive(&mut buf)? {
                Event::Request(req) => {
                    let out = req.data().to_ascii_uppercase();
                    req.reply(out.len() as i64, &out)?;
                }
                Event::Pulse(p) if p.code == PULSE_STOP => {
                    println!("server: stop pulse received");
                    return Ok(());
                }
                Event::Pulse(_) => {}
            }
        }
    });

    for word in ["hello qnx", "safe rust", "message passing"] {
        let mut reply = [0u8; 256];
        let n = conn.send(word.as_bytes(), &mut reply)? as usize;
        println!(
            "client: {word:?} -> {:?}",
            std::str::from_utf8(&reply[..n]).unwrap()
        );
    }

    conn.send_pulse(10, PULSE_STOP, 0)?;
    server.join().expect("server panicked")?;
    Ok(())
}
