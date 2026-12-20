use mavlink_transport::EthernetTransport;
use std::error::Error;
use std::thread;
use std::time::Duration;

fn main() -> Result<(), Box<dyn Error>> {
    let transport = EthernetTransport::new("127.0.0.1:14550".parse()?, "127.0.0.1:14551".parse()?)?;

    println!("Local: {}", transport.local_addr()?);
    println!("Remote: {}", transport.remote_addr());

    let mut sequence = 0u32;

    loop {
        let message = format!("Hello Ethernet! Sequence: {}", sequence);

        let size = transport.send(message.as_bytes())?;

        println!("Sent {} bytes: {}", size, message);

        sequence = sequence.wrapping_add(1);

        thread::sleep(Duration::from_secs(1));
    }
}
