use mavlink_transport::{MavMessage, MavlinkDecoder, MavlinkEncoder};

use mavlink_transport::common::{COMMAND_LONG_DATA, MavCmd};

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let mut encoder = MavlinkEncoder::new(250, 1);
    let decoder = MavlinkDecoder::new();

    let message = MavMessage::COMMAND_LONG(COMMAND_LONG_DATA {
        command: MavCmd::MAV_CMD_REQUEST_MESSAGE,
        param1: 0.0,
        ..Default::default()
    });

    let frame = encoder.encode(&message)?;

    println!("Encoded: {:02X?}", frame);

    let (header, decoded) = decoder.decode(&frame)?;

    println!("Header: {:?}", header);
    println!("Message: {:?}", decoded);

    assert_eq!(message, decoded);

    Ok(())
}
