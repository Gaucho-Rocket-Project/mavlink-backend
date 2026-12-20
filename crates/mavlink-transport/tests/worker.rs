use mavlink_transport::{
    EthernetTransport, MavMessage, MavlinkClient, MavlinkEncoder, ReceiveEvent, ReceiveWorker,
};

use mavlink_transport::common::{HEARTBEAT_DATA, MavAutopilot, MavModeFlag, MavState, MavType};

use std::{
    net::UdpSocket,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

#[test]
fn background_receive_worker() {
    let peer = UdpSocket::bind("127.0.0.1:0").unwrap();

    let transport =
        EthernetTransport::new("127.0.0.1:0".parse().unwrap(), peer.local_addr().unwrap()).unwrap();

    transport
        .set_read_timeout(Some(Duration::from_millis(100)))
        .unwrap();

    let local_addr = transport.local_addr().unwrap();

    let client = Arc::new(MavlinkClient::<_, MavMessage>::new(transport, 250, 1));

    let worker = ReceiveWorker::start(Arc::clone(&client), 16).unwrap();

    let heartbeat = MavMessage::HEARTBEAT(HEARTBEAT_DATA {
        custom_mode: 0,
        mavtype: MavType::MAV_TYPE_GENERIC,
        autopilot: MavAutopilot::MAV_AUTOPILOT_INVALID,
        base_mode: MavModeFlag::empty(),
        system_status: MavState::MAV_STATE_STANDBY,
        mavlink_version: 3,
    });

    let mut encoder = MavlinkEncoder::new(1, 1);
    let frame = encoder.encode(&heartbeat).unwrap();

    // Simulate an incoming message.
    peer.send_to(&frame, local_addr).unwrap();

    let deadline = Instant::now() + Duration::from_secs(2);

    let event = loop {
        match worker.try_recv() {
            Ok(event) => break event,

            Err(std::sync::mpsc::TryRecvError::Empty) => {
                assert!(Instant::now() < deadline, "Timed out waiting for message",);

                thread::sleep(Duration::from_millis(10));
            }

            Err(err) => panic!("{err}"),
        }
    };

    match event {
        ReceiveEvent::Message { header, message } => {
            assert_eq!(header.system_id, 1);
            assert_eq!(header.component_id, 1);
            assert_eq!(message, heartbeat);
        }

        ReceiveEvent::Error(err) => {
            panic!("Unexpected receive error: {err}");
        }
    }

    assert!(worker.is_running());
    assert_eq!(worker.dropped_events(), 0);

    worker.stop().unwrap();
}
