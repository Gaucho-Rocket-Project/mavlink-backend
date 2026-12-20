//! Tests binary transparency between two serial interfaces.
//!
//! Opens separate transmitting and receiving serial ports,
//! sends a fixed binary payload, and verifies that the
//! received bytes match the original payload.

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
        .ok_or("Usage: serial_binary_link <tx_port> <rx_port> [baud]")?;

    let rx_port = args.next().ok_or("Missing receiver port")?;

    let baud_rate: u32 = args.next().unwrap_or_else(|| "9600".to_string()).parse()?;

    if tx_port == rx_port {
        return Err("TX and RX ports must be different".into());
    }

    let timeout = Duration::from_millis(100);

    let mut tx = serialport::new(&tx_port, baud_rate)
        .timeout(timeout)
        .open()?;

    let mut rx = serialport::new(&rx_port, baud_rate)
        .timeout(timeout)
        .open()?;

    println!("TX port:   {tx_port}");
    println!("RX port:   {rx_port}");
    println!("Baud rate: {baud_rate}");

    // Include null bytes, high-bit bytes, and non-ASCII values.
    let payload: [u8; 8] = [0x00, 0x01, 0x02, 0x7F, 0x80, 0xAA, 0xFE, 0xFF];

    // Discard any previously received data.
    rx.clear(serialport::ClearBuffer::Input)?;

    tx.write_all(&payload)?;
    tx.flush()?;

    println!("Sent:     {:02X?}", payload);

    let mut received = Vec::new();
    let mut buffer = [0u8; 256];
    let deadline = Instant::now() + Duration::from_secs(5);

    while received.len() < payload.len() {
        if Instant::now() >= deadline {
            println!("Received: {:02X?}", received);
            return Err("Binary transmission timed out".into());
        }

        match rx.read(&mut buffer) {
            Ok(size) => {
                received.extend_from_slice(&buffer[..size]);
            }

            Err(err)
                if matches!(
                    err.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) => {}

            Err(err) => return Err(err.into()),
        }
    }

    println!("Received: {:02X?}", received);

    if received.as_slice() != payload.as_slice() {
        return Err("Binary payload mismatch".into());
    }

    println!("Binary transmission passed!");

    Ok(())
}
