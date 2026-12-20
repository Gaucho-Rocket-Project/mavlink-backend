//! Tests MAVLink frame reconstruction across two serial interfaces.
//!
//! Sends a simulated heartbeat frame through one serial transport
//! and verifies that a second serial transport reconstructs the
//! original frame.
//!
//! Usage:
//! cargo run --example serial_transport_link -- <tx_port> <rx_port> [baud]

use mavlink_transport::{SerialConfig, SerialTransport, Transport};
use std::{
    env,
    error::Error,
    io,
    time::{Duration, Instant},
};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);

    let tx_port = args
        .next()
        .ok_or("Usage: serial_transport_link <tx_port> <rx_port> [baud]")?;

    let rx_port = args.next().ok_or("Missing receiver port")?;

    let baud_rate: u32 = args.next().unwrap_or_else(|| "9600".to_string()).parse()?;

    if tx_port == rx_port {
        return Err("TX and RX ports must be different".into());
    }

    let timeout = Duration::from_millis(100);

    println!("TX port:   {tx_port}");
    println!("RX port:   {rx_port}");
    println!("Baud rate: {baud_rate}");

    let transmitter = SerialTransport::new(SerialConfig {
        port: tx_port,
        baud_rate,
        timeout,
    })?;

    let receiver = SerialTransport::new(SerialConfig {
        port: rx_port,
        baud_rate,
        timeout,
    })?;

    // Simulated MAVLink 2 heartbeat frame, reused
    // from the existing serial loopback example.
    let frame: [u8; 21] = [
        0xFD, 0x09, 0x00, 0x00, 0x00, 0xFA, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x06,
        0x08, 0x00, 0x04, 0x03, 0xFC, 0x42,
    ];

    let sent = transmitter.send(&frame)?;

    println!("Sent: {sent} bytes");
    println!("TX frame: {:02X?}", frame);

    let mut buffer = [0u8; 1024];
    let deadline = Instant::now() + Duration::from_secs(5);

    loop {
        if Instant::now() >= deadline {
            return Err("Frame reception timed out".into());
        }

        match receiver.receive(&mut buffer) {
            Ok(size) => {
                println!("Received: {size} bytes");
                println!("RX frame: {:02X?}", &buffer[..size]);

                if &buffer[..size] != frame.as_slice() {
                    return Err("Received frame does not match".into());
                }

                println!("Serial transport link passed!");
                break;
            }

            Err(err)
                if matches!(
                    err.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) => {}

            Err(err) => return Err(err.into()),
        }
    }

    Ok(())
}
