use std::time::Duration;

use wire_weaver::prelude::{SerializeShrinkWrap, SerializeShrinkWrapOwned};
use wire_weaver::shrink_wrap::{RefBox, RefVec};
use wire_weaver::ww_version::{ApiHash, ApiHashPair};
use ww_client_server::extended::ExtendedKind;
use ww_client_server::mount::{ApiTag, LoadCount};
use ww_client_server::observe::ObserveRequest;
use ww_tap::{Framer, Medium};
use ww_tape::{BlockKind, BodyCodec, FileBlocks};

use super::*;
use crate::test_tape::{TestTape, host_session};
use ww_tap::{LinkEvent, Tap};

/// A link's set-up session is put after its first one. A reader that read on to such
/// a record has seen that session: it is not a third one. A reader that starts at it takes it.
#[test]
fn a_session_put_again_is_not_a_new_session() {
    let (tape, clock) = TestTape::with_fake_clock();
    let mut link = tape.link();
    link.session(&host_session(Medium::InProcessUsb, Framer::None, 64, "dev"));
    tape.add_bundle(b"hash", b"bundle");
    *clock.lock().unwrap() += Duration::from_millis(1);
    let mut set_up = host_session(Medium::InProcessUsb, Framer::None, 64, "dev");
    set_up.device_info = RefVec::Slice { slice: &[1, 2, 3] };
    link.session(&set_up);
    for _ in 0..8 {
        link.link_event(&LinkEvent::Disconnected {
            reason: "done",
            keep_streams: false,
        });
        tape.flush();
    }

    let file = tape.file();
    let mut decoder = Decoder::default().with_resolver(crate::test_resolver());
    let mut blocks = FileBlocks::new(&file[..]);
    while let Some(b) = blocks.next_good(|e| panic!("{e}")) {
        decoder.feed(&b);
    }
    decoder.finish();
    let mut seen = vec![];
    while let Some(d) = decoder.next() {
        seen.push(match d.what {
            What::Session(s) => format!("session {}", s.device_info.len()),
            What::LinkEvent(LinkEventOwned::Disconnected { .. }) => "disconnected".into(),
            other => format!("{other:?}"),
        });
    }
    let mut want = vec!["session 0".to_owned(), "session 3".to_owned()];
    want.extend(std::iter::repeat_n("disconnected".to_owned(), 8));
    assert_eq!(seen, want);
    // a reader that starts at the session's last put never read its first write: the put is news
    let all = tape.blocks();
    let session_track = tape.track(0, ww_tap::ids::SESSION).unwrap();
    let holds_session = |b: &Vec<u8>| {
        let b = ww_tape::Block::read(b).unwrap();
        b.is_repeat()
            && b.records()
                .any(|r| r.unwrap().track == ww_tape::RecordTrack::Data(session_track))
    };
    let last = all.iter().rposition(holds_session).unwrap();
    let first_write = all.iter().position(holds_session).unwrap();
    assert!(last > first_write, "the session is put again");
    let mut decoder = Decoder::default().with_resolver(crate::test_resolver());
    for b in &all[last..] {
        decoder.feed(&ww_tape::Block::read(b).unwrap());
    }
    decoder.finish();
    let mut seen = vec![];
    while let Some(d) = decoder.next() {
        if let What::Session(s) = d.what {
            seen.push(s.device_info.len());
        }
    }
    assert_eq!(seen, [3]);
}

/// A records block whose lz4 body doesn't decode is reported, not taken for an empty block.
#[test]
fn a_bad_coded_body_is_reported() {
    let (tape, _clock) = TestTape::with_fake_clock();
    let mut link = tape.link();
    link.session(&host_session(Medium::InProcessUsb, Framer::None, 64, "dev"));
    for _ in 0..20 {
        link.link_event(&LinkEvent::Disconnected {
            reason: "again and again",
            keep_streams: false,
        });
    }
    tape.flush();
    let mut records = None;
    for bytes in tape.blocks() {
        let b = ww_tape::Block::read(&bytes).unwrap();
        if b.kind == BlockKind::Records
            && b.first_track() != Some(ww_tape::RecordTrack::Definitions)
        {
            records = Some(bytes.clone());
        }
    }
    let plain = records.unwrap();
    let mut coded = vec![0u8; ww_tape::coded_len_max(plain.len())];
    let n = ww_tape::code_body(&plain, BodyCodec::LZ4, &mut coded).unwrap();
    coded.truncate(n);
    // the decoded length after the codec byte: another one than the lz4 bytes give, the CRC made good again
    coded[33] = 0x7f;
    let crc = crc::Crc::<u32>::new(&crc::CRC_32_ISCSI).checksum(&coded[..n - 4]);
    coded[n - 4..].copy_from_slice(&crc.to_le_bytes());
    let block = ww_tape::Block::read(&coded).unwrap();
    let mut decoder = Decoder::default().with_resolver(crate::test_resolver());
    decoder.feed(&block);
    let d = decoder.next().unwrap();
    assert!(
        matches!(d.what, What::BadBody { seq, .. } if seq == block.seq),
        "{:?}",
        d.what
    );
    assert_eq!(decoder.stats.blocks_bad, 1);
}

/// A capture carries the tape's and the tap's own bundles: both crates' current versions have a
/// snapshot, so a version bump without `just save-snapshots` fails here.
#[test]
fn the_tape_and_tap_bundles_are_in_the_snapshots() {
    for api in [ww_tape::api(), ww_tap::api()] {
        let bundle = crate::test_resolver()
            .snapshot(&api.make_owned())
            .expect("a snapshot of the current version");
        assert_eq!(bundle.ext_crates[0], api.make_owned());
    }
}

fn bytes(x: &impl SerializeShrinkWrap) -> Vec<u8> {
    let mut buf = [0u8; 256];
    x.to_ww_bytes(&mut buf).unwrap().to_vec()
}

/// Records fed one by one: a session put again is not news, a gap is given out and counted.
#[test]
fn record_input_sessions_and_gaps() {
    let mut d = Decoder::default().with_resolver(crate::test_resolver());
    let session = |peer: &str| {
        let s = host_session(Medium::InProcessUsb, Framer::None, 64, peer);
        SessionOwned::from_ww_bytes_owned(&bytes(&s)).unwrap()
    };
    d.session(0, 10, session("dev"));
    d.record(
        0,
        ww_tap::ids::SESSION,
        20,
        &session("dev").to_ww_bytes_owned().unwrap(),
    );
    d.gap(0, 5);
    let event = LinkEvent::Disconnected {
        reason: "done",
        keep_streams: false,
    };
    d.record(0, ww_tap::ids::EVENTS, 30, &bytes(&event));
    d.session(1, 40, session("other"));
    let mut seen = vec![];
    while let Some(x) = d.next() {
        seen.push(match x.what {
            What::Session(s) => format!("{:?} {} session {}", x.link, x.t, s.peer),
            What::Gap { items } => format!("{:?} {} gap {items}", x.link, x.t),
            What::LinkEvent(_) => format!("{:?} {} event", x.link, x.t),
            other => format!("{other:?}"),
        });
    }
    assert_eq!(
        seen,
        [
            "Some(0) 10 session dev",
            "Some(0) 20 gap 5",
            "Some(0) 30 event",
            "Some(1) 40 session other"
        ]
    );
    let stats = d.stats.take();
    assert_eq!(stats.records_missed, 5);
    assert_eq!((stats.from_ns, stats.to_ns), (Some(10), 40));
    assert!(stats.report().contains("5 records missing from the input"));
}

/// Two devices of one API in one capture: the decoder numbers their links by identity, and a reader picks a device
/// by its serial ([ww_tap::dims::PEER]), whichever link number the producer gave it.
#[test]
fn a_reader_picks_a_device_by_its_serial() {
    let (tape, _clock) = TestTape::with_fake_clock();
    let mut a = tape.link();
    let mut b = tape.link();
    b.session(&host_session(Medium::Usb, Framer::None, 64, "SN-B"));
    a.session(&host_session(Medium::Usb, Framer::None, 64, "SN-A"));
    a.link_event(&LinkEvent::Error { what: "on A" });
    b.link_event(&LinkEvent::Error { what: "on B" });
    tape.flush();
    let mut decoder = Decoder::default().with_resolver(crate::test_resolver());
    for bytes in tape.blocks() {
        decoder.feed(&ww_tape::Block::read(&bytes).unwrap());
    }
    decoder.finish();
    let link = decoder
        .find_link(ww_tap::dims::PEER, "SN-B")
        .expect("SN-B's link");
    let identity = decoder.link_identity(link).unwrap();
    assert_eq!(identity.to_string(), "medium=usb peer=SN-B");
    assert_eq!(decoder.find_link(ww_tap::dims::PEER, "SN-C"), None);
    let mut of_b = vec![];
    while let Some(d) = decoder.next() {
        if d.link == Some(link)
            && let What::LinkEvent(LinkEventOwned::Error { what }) = d.what
        {
            of_b.push(what);
        }
    }
    assert_eq!(of_b, ["on B"]);
}

/// A message's API title, or its first word, and the number of the request it answers.
type ApiReading = Option<(String, Option<u64>)>;

/// Feeds `messages` (direction, kind, bytes) to a host's tap after a hello of link generation `generation`, and gives
/// back each message's sender and what its API reading is: the title's first word, and the request a reply is for.
fn read_messages(
    generation: Option<u8>,
    messages: &[(Dir, Kind, Vec<u8>)],
) -> Vec<(Option<Role>, ApiReading)> {
    let first_word = |title: String| title.split(' ').next().unwrap().to_owned();
    read_titles(DecoderConfig::default(), generation, messages)
        .into_iter()
        .map(|(sender, api)| (sender, api.map(|(title, no)| (first_word(title), no))))
        .collect()
}

/// [read_messages] by a decoder of these settings, with the whole titles.
fn read_titles(
    config: DecoderConfig,
    generation: Option<u8>,
    messages: &[(Dir, Kind, Vec<u8>)],
) -> Vec<(Option<Role>, ApiReading)> {
    let mut d = Decoder::new(config).with_resolver(crate::test_resolver());
    let session = host_session(Medium::Can, Framer::None, 64, "dev");
    d.record(0, ids::SESSION, 0, &bytes(&session));
    let hello = generation.map(|link| {
        let mut hello = Hello::new(Role::Device, 1, 7);
        hello.generations.link = link;
        (Dir::Rx, Kind::Hello, hello.to_bytes().to_vec())
    });
    let mut next_no = [0u64; 2];
    for (t, (dir, kind, payload)) in (1u64..).zip(hello.iter().chain(messages)) {
        let no = &mut next_no[*dir as usize];
        let record = ww_tap::Message {
            no: wire_weaver::shrink_wrap::UVlq64(*no),
            kind: *kind as u8,
            bytes: RefVec::Slice { slice: payload },
        };
        *no += 1;
        let stream = match dir {
            Dir::Tx => ids::TX_MESSAGES,
            Dir::Rx => ids::RX_MESSAGES,
        };
        d.record(0, stream, t, &bytes(&record));
    }
    d.finish();
    let mut read = vec![];
    while let Some(x) = d.next() {
        if let What::Message(m) = x.what
            && m.kind != Kind::Hello as u8
        {
            let api = m.api.map(|a| (a.title, a.reply_to.map(|(no, _)| no)));
            read.push((m.sender, api));
        }
    }
    read
}

fn request(seq: u32) -> Vec<u8> {
    request_of(seq, RequestKind::Read)
}

fn request_of(seq: u32, kind: RequestKind<'_>) -> Vec<u8> {
    bytes(&Request {
        seq: UVlq32Backfill(seq),
        path_kind: PathKind::Absolute {
            path: RefVec::Slice { slice: &[] },
        },
        priority: wire_weaver::Priority::NORMAL.to_wire(),
        context: Default::default(),
        kind,
    })
}

fn event(seq: u32) -> Vec<u8> {
    bytes(&Event {
        seq: wire_weaver::shrink_wrap::UVlq32(seq),
        result: Ok(ww_client_server::EventKind::Written),
    })
}

fn api(what: &str, reply_to: Option<u64>) -> ApiReading {
    Some((what.to_owned(), reply_to))
}

/// A capture from before link generation 2 has the answers on Data0, and so may one that starts after the hello: they
/// are read by their direction.
#[test]
fn answers_on_data0_of_an_old_capture() {
    for generation in [Some(1), None] {
        let read = read_messages(
            generation,
            &[
                (Dir::Tx, Kind::Data0, request(5)),
                (Dir::Rx, Kind::Data0, event(5)),
                (Dir::Tx, Kind::Ping, vec![]),
                (Dir::Rx, Kind::Ping, vec![]),
                (Dir::Rx, Kind::Loopback, vec![0; 8]),
                // the reason alone: its last byte is no role
                (Dir::Rx, Kind::Disconnect, vec![1, b'H']),
            ],
        );
        let (host, device) = (Some(Role::Host), Some(Role::Device));
        let want = [
            (host, api("Request", None)),
            (device, api("Event", Some(0))),
            (host, None),
            (device, None),
            (device, None),
            (device, None),
        ];
        assert_eq!(read, want, "generation {generation:?}");
    }
}

/// From link generation 2 on a message tells its sender: two peers that call each other with the same seqs on one
/// link keep their calls apart.
#[test]
fn sessions_both_ways_on_one_link() {
    let read = read_messages(
        Some(2),
        &[
            (Dir::Tx, Kind::Data0, request(5)),
            (Dir::Rx, Kind::Data0, request(5)),
            (Dir::Tx, Kind::Data2, event(5)),
            (Dir::Rx, Kind::Data2, event(5)),
            (Dir::Rx, Kind::Ping, vec![]),
            (Dir::Tx, Kind::DevicePing, vec![]),
            (Dir::Tx, Kind::DeviceLoopback, vec![0; 8]),
            (Dir::Rx, Kind::Disconnect, vec![0, b'H']),
            (Dir::Rx, Kind::Disconnect, vec![0, b'D']),
            (Dir::Rx, Kind::Data1, vec![1, 2, 3]),
        ],
    );
    let (host, device) = (Some(Role::Host), Some(Role::Device));
    let want = [
        (host, api("Request", None)),
        (host, api("Request", None)),
        // the peer's request is its second message, after the hello
        (device, api("Event", Some(1))),
        (device, api("Event", Some(0))),
        (host, None),
        (device, None),
        (device, None),
        (host, None),
        (device, None),
        (None, None),
    ];
    assert_eq!(read, want);
}

/// `op` as a request.
fn extended(op: &ExtendedKind<'_>) -> Vec<u8> {
    let kind = RequestKind::Extended {
        op: RefBox::new(op),
    };
    request_of(5, kind)
}

fn slot_api() -> ApiTag {
    let hash = ApiHashPair {
        no_docs: ApiHash::new(&[9, 8, 7, 6]),
        with_docs: ApiHash::new(&[]),
    };
    ApiTag::of(&hash).unwrap()
}

/// The titles of the request `sent`, with explanations and without.
fn titles_of(sent: &[u8]) -> [String; 2] {
    [true, false].map(|explain| {
        let config = DecoderConfig {
            explain,
            ..DecoderConfig::default()
        };
        let messages = [(Dir::Tx, Kind::Data0, sent.to_vec())];
        let (_, api) = read_titles(config, Some(2), &messages).remove(0);
        api.unwrap().0
    })
}

/// A request into a mount slot names the API it was built for around what it does (SRV-129): it is titled by what it
/// does, so its reply is explained as that.
#[test]
fn a_request_into_a_slot_is_what_it_does_there() {
    let cfg = ObserveRequest {
        entries: RefVec::Slice { slice: &[] },
        patch: false,
        budget: None,
    };
    let observe = RequestKind::Observe {
        cfg: RefBox::new(&cfg),
    };
    let sent = extended(&ExtendedKind::InMount {
        api: slot_api(),
        kind: RefBox::new(&observe),
    });

    let kind = Request::from_ww_bytes(&sent).unwrap().kind;
    assert!(matches!(kind_inside(&kind), RequestKind::Observe { .. }));
    for title in titles_of(&sent) {
        assert!(title.starts_with("Request Observe"), "{title}");
    }
}

/// A commit into a slot also names the load its values were staged in, one wrapper further in (SRV-129).
#[test]
fn a_commit_for_a_load_of_a_slot_is_a_commit() {
    let commit = RequestKind::Commit;
    let in_load = ExtendedKind::InLoad {
        load: LoadCount(3),
        kind: RefBox::new(&commit),
    };
    let for_a_load = RequestKind::Extended {
        op: RefBox::new(&in_load),
    };
    let sent = extended(&ExtendedKind::InMount {
        api: slot_api(),
        kind: RefBox::new(&for_a_load),
    });

    let kind = Request::from_ww_bytes(&sent).unwrap().kind;
    assert!(matches!(kind_inside(&kind), RequestKind::Commit));
    for title in titles_of(&sent) {
        assert!(title.starts_with("Request Commit"), "{title}");
    }
}
