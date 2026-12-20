//! Tests serial frame reconstruction using UART loopback.

use mavlink_transport::{SerialConfig, SerialTransport, Transport};
use std::{
    env,
    error::Error,
    io,
    time::{Duration, Instant},
};

fn main() -> Result<(), Box<dyn Error>> {
    let port = env::args()
        .nth(1)
        .ok_or("Usage: serial_transport_loopback <port>")?;

    let transport = SerialTransport::new(SerialConfig {
        port,
        baud_rate: 9600,
        timeout: Duration::from_millis(100),
    })?;

    let frame = [
        0xFD, 0x09, 0x00, 0x00, 0x00, 0xFA, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x06,
        0x08, 0x00, 0x04, 0x03, 0xFC, 0x42,
    ];

    let sent = transport.send(&frame)?;

    println!("Sent: {sent} bytes");

    let mut buffer = [0u8; 1024];
    let deadline = Instant::now() + Duration::from_secs(2);

    loop {
        match transport.receive(&mut buffer) {
            Ok(size) => {
                println!("Received: {size} bytes");
                println!("Frame: {:02X?}", &buffer[..size]);

                assert_eq!(&buffer[..size], &frame);

                println!("Serial transport loopback passed!");
                break;
            }

            Err(err)
                if matches!(
                    err.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) =>
            {
                if Instant::now() >= deadline {
                    return Err("Loopback timed out".into());
                }
            }

            Err(err) => return Err(err.into()),
        }
    }

    Ok(())
}
