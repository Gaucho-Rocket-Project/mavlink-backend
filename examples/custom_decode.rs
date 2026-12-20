use mavlink_gse::MavMessage;
use mavlink_transport::MavlinkDecoder;

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let decoder = MavlinkDecoder::new();

    let frame: [u8; 26] = [
        0xFD, 0x0E, 0x00, 0x00, 0x8D, 0x01, 0x01, 0x15, 0xA4, 0x00, 0xB4, 0x57, 0x7A, 0xCF, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFA, 0x01, 0x4C, 0x07,
    ];

    let (header, message) = decoder.decode::<MavMessage>(&frame)?;

    println!("Header: {:?}", header);

    match message {
        MavMessage::GSE_RELAY_STATUS(_) => {
            println!("Decoded GSE_RELAY_STATUS successfully");
        }

        other => {
            println!("Unexpected message: {:?}", other);
        }
    }

    Ok(())
}
