//! Demonstrates receiving MAVLink messages with typed
//! error handling.

use mavlink_transport::{EthernetTransport, MavMessage, MavlinkClient, MavlinkError};

use std::error::Error;
use std::time::Duration;

fn main() -> Result<(), Box<dyn Error>> {
    let transport =
        EthernetTransport::new("0.0.0.0:14550".parse()?, "192.168.10.2:14551".parse()?)?;

    transport.set_read_timeout(Some(Duration::from_secs(1)))?;

    let client = MavlinkClient::new(transport, 250, 1);

    println!("Listening on {}", client.transport().local_addr()?);

    loop {
        match client.receive() {
            Ok((header, message)) => {
                println!(
                    "[SYS: {} COMP: {} SEQ: {}]",
                    header.system_id, header.component_id, header.sequence
                );

                match message {
                    MavMessage::HEARTBEAT(data) => {
                        println!("Heartbeat: {:?}", data);
                    }

                    MavMessage::COMMAND_ACK(data) => {
                        println!("Command: {:?}", data.command);
                        println!("Result: {:?}", data.result);
                    }

                    other => {
                        println!("Message: {:?}", other);
                    }
                }
            }

            Err(MavlinkError::Timeout) | Err(MavlinkError::WouldBlock) => {
                println!("No incoming data");
            }

            Err(MavlinkError::Decode(err)) => {
                eprintln!("Invalid MAVLink message: {}", err);
            }

            Err(err) => {
                eprintln!("Communication failed: {}", err);
                break;
            }
        }
    }

    Ok(())
}
