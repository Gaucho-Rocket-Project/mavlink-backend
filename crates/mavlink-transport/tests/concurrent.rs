use mavlink_transport::{EthernetTransport, MavMessage, MavlinkClient};

use mavlink_transport::common::{HEARTBEAT_DATA, MavAutopilot, MavModeFlag, MavState, MavType};

use std::{net::UdpSocket, sync::Arc, thread, time::Duration};

#[test]
fn concurrent_send_receive() {
    let peer = UdpSocket::bind("127.0.0.1:0").unwrap();

    peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();

    let transport =
        EthernetTransport::new("127.0.0.1:0".parse().unwrap(), peer.local_addr().unwrap()).unwrap();

    transport
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();

    let client = Arc::new(MavlinkClient::<_, MavMessage>::new(transport, 250, 1));

    let rx_client = Arc::clone(&client);

    // Receive on a separate thread.
    let receiver = thread::spawn(move || rx_client.receive().unwrap());

    let heartbeat = MavMessage::HEARTBEAT(HEARTBEAT_DATA {
        custom_mode: 0,
        mavtype: MavType::MAV_TYPE_GCS,
        autopilot: MavAutopilot::MAV_AUTOPILOT_INVALID,
        base_mode: MavModeFlag::empty(),
        system_status: MavState::MAV_STATE_ACTIVE,
        mavlink_version: 3,
    });

    // Transmit from the main thread.
    assert_eq!(client.send(&heartbeat).unwrap(), 21);

    // Echo the message back to the client.
    let mut buffer = [0u8; 1024];

    let (size, sender) = peer.recv_from(&mut buffer).unwrap();

    peer.send_to(&buffer[..size], sender).unwrap();

    // Retrieve the decoded message.
    let (header, message) = receiver.join().unwrap();

    assert_eq!(header.system_id, 250);
    assert_eq!(header.component_id, 1);
    assert_eq!(header.sequence, 0);
    assert_eq!(message, heartbeat);
    assert_eq!(client.sequence().unwrap(), 1);
}
