//! Tests MAVLink heartbeat encoding and decoding over
//! two independent serial transports.
//!
//! This example is intended for isolated bench testing.
//!
//! Usage:
//! cargo run --example serial_heartbeat_link -- <tx_port> <rx_port> [baud]

use mavlink_transport::{MavMessage, MavlinkClient, MavlinkError, SerialConfig, SerialTransport};

use mavlink_transport::common::{HEARTBEAT_DATA, MavAutopilot, MavModeFlag, MavState, MavType};

use std::{
    env,
    error::Error,
    time::{Duration, Instant},
};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);

    let tx_port = args
        .next()
        .ok_or("Usage: serial_heartbeat_link <tx_port> <rx_port> [baud]")?;

    let rx_port = args.next().ok_or("Missing receiver port")?;

    let baud_rate: u32 = args.next().unwrap_or_else(|| "9600".to_string()).parse()?;

    if tx_port == rx_port {
        return Err("TX and RX ports must be different".into());
    }

    let timeout = Duration::from_millis(100);

    println!("TX port:   {tx_port}");
    println!("RX port:   {rx_port}");
    println!("Baud rate: {baud_rate}");

    let tx_transport = SerialTransport::new(SerialConfig {
        port: tx_port,
        baud_rate,
        timeout,
    })?;

    let rx_transport = SerialTransport::new(SerialConfig {
        port: rx_port,
        baud_rate,
        timeout,
    })?;

    // Independent clients with simulated system IDs.
    let transmitter: MavlinkClient<_, MavMessage> = MavlinkClient::new(tx_transport, 42, 1);

    let receiver: MavlinkClient<_, MavMessage> = MavlinkClient::new(rx_transport, 43, 1);

    let heartbeat = MavMessage::HEARTBEAT(HEARTBEAT_DATA {
        custom_mode: 0,
        mavtype: MavType::MAV_TYPE_GENERIC,
        autopilot: MavAutopilot::MAV_AUTOPILOT_INVALID,
        base_mode: MavModeFlag::empty(),
        system_status: MavState::MAV_STATE_STANDBY,
        mavlink_version: 3,
    });

    let size = transmitter.send(&heartbeat)?;

    println!("\nSent heartbeat: {size} bytes");
    println!("Next sequence: {}", transmitter.sequence()?);

    let deadline = Instant::now() + Duration::from_secs(5);

    loop {
        if Instant::now() >= deadline {
            return Err("Heartbeat reception timed out".into());
        }

        match receiver.receive() {
            Ok((header, message)) => {
                println!(
                    "\n[SYS: {} COMP: {} SEQ: {}]",
                    header.system_id, header.component_id, header.sequence
                );

                match message {
                    MavMessage::HEARTBEAT(data) => {
                        println!("Heartbeat: {data:#?}");

                        assert_eq!(header.system_id, 42);
                        assert_eq!(header.component_id, 1);
                        assert_eq!(data.mavlink_version, 3);

                        assert_eq!(data.system_status, MavState::MAV_STATE_STANDBY);

                        println!("\nHeartbeat link test passed!");
                        break;
                    }

                    _ => return Err("Unexpected MAVLink message".into()),
                }
            }

            Err(MavlinkError::Timeout | MavlinkError::WouldBlock) => {}

            Err(err) => return Err(err.into()),
        }
    }

    Ok(())
}
