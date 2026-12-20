//! Lists available USB serial devices.

use mavlink_transport::available_usb_ports;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let devices = available_usb_ports()?;

    println!("Found {} USB serial devices\n", devices.len());

    for device in devices {
        println!("Port: {}", device.port);
        println!("  VID: {:04X}", device.vid);
        println!("  PID: {:04X}", device.pid);
        println!(
            "  Product: {}",
            device.product.as_deref().unwrap_or("Unknown"),
        );
        println!();
    }

    Ok(())
}
