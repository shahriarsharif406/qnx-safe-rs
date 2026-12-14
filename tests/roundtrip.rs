use qnx_safe::mock::MockBackend;
use qnx_safe::{Channel, Error, Event};
use std::sync::Arc;
use std::thread;

fn be() -> Arc<MockBackend> {
    Arc::new(MockBackend::new())
}

#[test]
fn request_reply_roundtrip() {
    let be = be();
    let ch = Channel::create(&be).unwrap();
    let conn = ch.connect().unwrap();

    let server = thread::spawn(move || {
        let mut buf = [0u8; 64];
        match ch.receive(&mut buf).unwrap() {
            Event::Request(req) => {
                let up = req.data().to_ascii_uppercase();
                req.reply(7, &up).unwrap();
            }
            Event::Pulse(_) => panic!("unexpected pulse"),
        };
    });

    let mut out = [0u8; 16];
    let status = conn.send(b"hello", &mut out).unwrap();
    assert_eq!(status, 7);
    assert_eq!(&out[..5], b"HELLO");
    server.join().unwrap();
}

#[test]
fn dropping_request_releases_client_with_eio() {
    let be = be();
    let ch = Channel::create(&be).unwrap();
    let conn = ch.connect().unwrap();

    let server = thread::spawn(move || {
        let mut buf = [0u8; 8];
        let ev = ch.receive(&mut buf).unwrap();
        drop(ev); // forgot to reply
    });

    let mut out = [0u8; 4];
    let status = conn.send(b"x", &mut out).unwrap();
    assert_eq!(status, -5); // -EIO, not a hang
    server.join().unwrap();
}

#[test]
fn pulses_arrive_without_blocking_sender() {
    let be = be();
    let ch = Channel::create(&be).unwrap();
    let conn = ch.connect().unwrap();
    conn.send_pulse(10, 3, 42).unwrap();

    let mut buf = [0u8; 8];
    match ch.receive(&mut buf).unwrap() {
        Event::Pulse(p) => {
            assert_eq!(p.code, 3);
            assert_eq!(p.value, 42);
        }
        Event::Request(_) => panic!("expected pulse"),
    };
}

#[test]
fn oversized_message_is_rejected_and_client_released() {
    let be = be();
    let ch = Channel::create(&be).unwrap();
    let conn = ch.connect().unwrap();

    let server = thread::spawn(move || {
        let mut small = [0u8; 2];
        let r = ch.receive(&mut small);
        assert!(matches!(
            r,
            Err(Error::BufferTooSmall {
                needed: 5,
                available: 2
            })
        ));
    });

    let mut out = [0u8; 1];
    let status = conn.send(b"abcde", &mut out).unwrap();
    assert_eq!(status, -90); // -EMSGSIZE
    server.join().unwrap();
}

#[test]
fn destroying_channel_wakes_blocked_receiver() {
    let be = be();
    let ch = Arc::new(Channel::create(&be).unwrap());
    let ch2 = Arc::clone(&ch);
    let waiter = thread::spawn(move || {
        let mut buf = [0u8; 8];
        ch2.receive(&mut buf).map(|_| ())
    });
    thread::sleep(std::time::Duration::from_millis(50));
    // Destroy via the backend while the receiver is blocked.
    qnx_safe::Backend::channel_destroy(&*be, 1).unwrap();
    assert_eq!(waiter.join().unwrap().unwrap_err(), Error::Closed);
    drop(ch);
}

#[test]
fn send_to_destroyed_channel_fails() {
    let be = be();
    let ch = Channel::create(&be).unwrap();
    let conn = ch.connect().unwrap();
    drop(ch);
    let mut out = [0u8; 1];
    assert_eq!(conn.send(b"x", &mut out), Err(Error::Os(9)));
}

#[test]
fn many_clients_one_server() {
    let be = be();
    let ch = Channel::create(&be).unwrap();
    let conns: Vec<_> = (0..8).map(|_| ch.connect().unwrap()).collect();

    let server = thread::spawn(move || {
        let mut buf = [0u8; 8];
        for _ in 0..8 {
            if let Event::Request(r) = ch.receive(&mut buf).unwrap() {
                let n = r.data()[0];
                r.reply(i64::from(n) * 2, &[]).unwrap();
            }
        }
    });

    let handles: Vec<_> = conns
        .into_iter()
        .enumerate()
        .map(|(i, c)| {
            thread::spawn(move || {
                let mut out = [0u8; 1];
                c.send(&[i as u8], &mut out).unwrap()
            })
        })
        .collect();
    let mut got: Vec<i64> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    got.sort();
    assert_eq!(got, (0..8).map(|i| i * 2).collect::<Vec<_>>());
    server.join().unwrap();
}
