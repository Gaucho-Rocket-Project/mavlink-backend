use mavlink_transport::EthernetTransport;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let transport =
        EthernetTransport::new("0.0.0.0:14550".parse()?, "192.168.10.2:14551".parse()?)?;

    println!("Listening on {}", transport.local_addr()?);

    let mut buffer = [0u8; 1024];

    loop {
        let (size, sender) = transport.receive(&mut buffer)?;
        let data = &buffer[..size];

        println!("\nReceived {} bytes from {}", size, sender);
        println!("Data: {:02X?}", data);

        // Check for a minimum-length MAVLink 2 frame.
        if size < 12 || data[0] != 0xFD {
            println!("Not a MAVLink 2 frame");
            continue;
        }

        let payload_length = data[1];
        let sequence = data[4];
        let system_id = data[5];
        let component_id = data[6];

        let message_id = u32::from_le_bytes([data[7], data[8], data[9], 0]);

        println!("--- MAVLink 2 Header ---");
        println!("Payload Length: {}", payload_length);
        println!("Sequence:       {}", sequence);
        println!("System ID:      {}", system_id);
        println!("Component ID:   {}", component_id);
        println!("Message ID:     {}", message_id);

        if message_id == 0 {
            println!("Message Type:   HEARTBEAT");
        }
    }
}
