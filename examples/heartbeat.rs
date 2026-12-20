//! Sends a single MAVLink heartbeat using MavlinkClient.

use mavlink_transport::{EthernetTransport, MavMessage, MavlinkClient};

use mavlink_transport::common::{HEARTBEAT_DATA, MavAutopilot, MavModeFlag, MavState, MavType};

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let client = MavlinkClient::new(
        EthernetTransport::new("0.0.0.0:14550".parse()?, "192.168.10.2:14551".parse()?)?,
        250,
        1,
    );

    let heartbeat = MavMessage::HEARTBEAT(HEARTBEAT_DATA {
        custom_mode: 0,
        mavtype: MavType::MAV_TYPE_GCS,
        autopilot: MavAutopilot::MAV_AUTOPILOT_INVALID,
        base_mode: MavModeFlag::empty(),
        system_status: MavState::MAV_STATE_ACTIVE,
        mavlink_version: 3,
    });

    let size = client.send(&heartbeat)?;

    println!("Sent heartbeat: {} bytes", size);
    println!("Next sequence: {}", client.sequence()?);

    Ok(())
}
