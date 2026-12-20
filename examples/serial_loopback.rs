//! Tests serial communication through a UART loopback.

use std::{
    env,
    error::Error,
    io::{Read, Write},
    time::Duration,
};

fn main() -> Result<(), Box<dyn Error>> {
    let port_name = env::args().nth(1).ok_or("Usage: serial_loopback <port>")?;

    let baud_rate = 9600;

    let mut port = serialport::new(&port_name, baud_rate)
        .timeout(Duration::from_secs(2))
        .open()?;

    println!("Opened: {}", port_name);
    println!("Baud rate: {}", baud_rate);

    let message = b"Hello UART!";

    port.write_all(message)?;

    println!("Sent: {}", String::from_utf8_lossy(message));

    let mut buffer = vec![0u8; message.len()];

    port.read_exact(&mut buffer)?;

    println!("Received: {}", String::from_utf8_lossy(&buffer));

    assert_eq!(buffer.as_slice(), message);

    println!("Loopback test passed!");

    Ok(())
}
