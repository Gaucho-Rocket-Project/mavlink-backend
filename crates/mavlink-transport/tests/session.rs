use mavlink_transport::{
    ConnectionStatus, EthernetTransport, MavMessage, MavlinkSession, ReceiveEvent,
    common::{HEARTBEAT_DATA, MavAutopilot, MavModeFlag, MavState, MavType},
};
use std::{
    net::UdpSocket,
    sync::mpsc::TryRecvError,
    thread,
    time::{Duration, Instant},
};

#[test]
fn session_send_receive() {
    let peer = UdpSocket::bind("127.0.0.1:0").unwrap();

    peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();

    let transport =
        EthernetTransport::new("127.0.0.1:0".parse().unwrap(), peer.local_addr().unwrap()).unwrap();

    transport
        .set_read_timeout(Some(Duration::from_millis(100)))
        .unwrap();

    let session = MavlinkSession::<_, MavMessage>::start(transport, 250, 1, 16).unwrap();

    assert_eq!(
        session.connection_status(Duration::from_secs(3)),
        ConnectionStatus::AwaitingData,
    );
    assert!(session.last_received_at().is_none());

    assert!(session.is_running());

    let heartbeat = MavMessage::HEARTBEAT(HEARTBEAT_DATA {
        custom_mode: 0,
        mavtype: MavType::MAV_TYPE_GCS,
        autopilot: MavAutopilot::MAV_AUTOPILOT_INVALID,
        base_mode: MavModeFlag::empty(),
        system_status: MavState::MAV_STATE_ACTIVE,
        mavlink_version: 3,
    });

    assert_eq!(session.send(&heartbeat).unwrap(), 21);

    // Echo the transmitted frame.
    let mut buffer = [0u8; 1024];

    let (size, sender) = peer.recv_from(&mut buffer).unwrap();

    peer.send_to(&buffer[..size], sender).unwrap();

    // Wait for the background worker's event.
    let deadline = Instant::now() + Duration::from_secs(2);

    let event = loop {
        match session.try_recv() {
            Ok(event) => break event,

            Err(TryRecvError::Empty) => {
                assert!(Instant::now() < deadline, "Timed out waiting for event",);

                thread::sleep(Duration::from_millis(10));
            }

            Err(err) => panic!("{err}"),
        }
    };

    match event {
        ReceiveEvent::Message { header, message } => {
            assert_eq!(header.system_id, 250);
            assert_eq!(header.component_id, 1);
            assert_eq!(header.sequence, 0);
            assert_eq!(message, heartbeat);
        }

        ReceiveEvent::Error(err) => {
            panic!("Unexpected receive error: {err}");
        }
    }

    assert_eq!(
        session.connection_status(Duration::from_secs(3)),
        ConnectionStatus::Active,
    );
    assert!(session.last_received_at().is_some());

    let stats = session.stats();

    assert_eq!(stats.tx_messages, 1);
    assert_eq!(stats.tx_bytes, 21);

    assert_eq!(stats.rx_packets, 1);
    assert_eq!(stats.rx_messages, 1);
    assert_eq!(stats.rx_bytes, 21);

    assert_eq!(stats.tx_errors, 0);
    assert_eq!(stats.rx_errors, 0);
    assert_eq!(stats.decode_errors, 0);

    assert_eq!(session.dropped_events(), 0);

    assert_eq!(session.sequence().unwrap(), 1);
    assert_eq!(session.dropped_events(), 0);

    session.stop().unwrap();
}
