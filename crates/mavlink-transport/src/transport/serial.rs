//! Serial communication interfaces and device discovery.

use super::Transport;
use crate::protocol::MavlinkFrameBuffer;
use serialport::{SerialPort, SerialPortType};
use std::{io, sync::Mutex, time::Duration};

/// Configuration for a serial communication interface.
#[derive(Debug, Clone)]
pub struct SerialConfig {
    /// Operating system serial device path.
    pub port: String,

    /// UART baud rate in bits per second.
    pub baud_rate: u32,

    /// Timeout for serial I/O operations.
    pub timeout: Duration,
}

/// Information about an available USB serial device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SerialDevice {
    /// Operating system device path.
    pub port: String,

    /// USB vendor identifier.
    pub vid: u16,

    /// USB product identifier.
    pub pid: u16,

    /// USB manufacturer name, if available.
    pub manufacturer: Option<String>,

    /// USB product name, if available.
    pub product: Option<String>,

    /// USB serial number, if available.
    pub serial_number: Option<String>,
}

/// Internal serial reception state.
struct SerialRx {
    port: Box<dyn SerialPort>,
    framing: MavlinkFrameBuffer,
}

/// A thread-safe serial MAVLink transport.
///
/// Uses independent reader and writer handles to allow
/// concurrent transmission and reception.
///
/// Incoming byte streams are buffered until complete
/// candidate MAVLink 2 frames are available.
pub struct SerialTransport {
    tx: Mutex<Box<dyn SerialPort>>,
    rx: Mutex<SerialRx>,
}

/// Discovers USB serial interfaces available on the host.
///
/// On macOS, only callout device paths are returned to
/// avoid listing the same physical interface twice.
///
/// # Errors
///
/// Returns an error if serial port enumeration fails.
pub fn available_usb_ports() -> serialport::Result<Vec<SerialDevice>> {
    let mut devices = Vec::new();

    for port in serialport::available_ports()? {
        #[cfg(target_os = "macos")]
        if !port.port_name.starts_with("/dev/cu.") {
            continue;
        }

        if let SerialPortType::UsbPort(info) = port.port_type {
            devices.push(SerialDevice {
                port: port.port_name,
                vid: info.vid,
                pid: info.pid,
                manufacturer: info.manufacturer,
                product: info.product,
                serial_number: info.serial_number,
            });
        }
    }

    devices.sort_by(|a, b| a.port.cmp(&b.port));

    Ok(devices)
}

impl SerialTransport {
    /// Opens and configures a serial transport.
    ///
    /// # Arguments
    ///
    /// * `config` - Serial port configuration.
    ///
    /// # Errors
    ///
    /// Returns an error if the serial port cannot be
    /// opened or cloned, or if the timeout is zero.
    pub fn new(config: SerialConfig) -> io::Result<Self> {
        if config.timeout.is_zero() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Serial timeout must be greater than zero",
            ));
        }

        let port = serialport::new(&config.port, config.baud_rate)
            .timeout(config.timeout)
            .open()?;

        let reader = port.try_clone()?;

        Ok(Self {
            tx: Mutex::new(port),
            rx: Mutex::new(SerialRx {
                port: reader,
                framing: MavlinkFrameBuffer::new(),
            }),
        })
    }
}

impl Transport for SerialTransport {
    /// Writes a complete byte slice to the serial interface.
    fn send(&self, data: &[u8]) -> io::Result<usize> {
        let mut tx = self
            .tx
            .lock()
            .map_err(|_| io::Error::other("Serial TX mutex poisoned"))?;

        tx.write_all(data)?;

        Ok(data.len())
    }

    /// Reads serial data and extracts one candidate
    /// MAVLink 2 frame.
    ///
    /// Partial frames remain buffered between calls.
    ///
    /// Returns `WouldBlock` when additional bytes are
    /// required to complete a frame.
    fn receive(&self, buffer: &mut [u8]) -> io::Result<usize> {
        let mut rx = self
            .rx
            .lock()
            .map_err(|_| io::Error::other("Serial RX mutex poisoned"))?;

        // Check for frames buffered during previous reads.
        if let Some(frame) = rx.framing.next_frame() {
            return copy_frame(&frame, buffer);
        }

        // Read another chunk from the serial interface.
        let mut chunk = [0u8; 256];

        let size = rx.port.read(&mut chunk)?;

        if size == 0 {
            return Err(io::ErrorKind::WouldBlock.into());
        }

        rx.framing.push(&chunk[..size])?;

        // Check whether the new data completed a frame.
        match rx.framing.next_frame() {
            Some(frame) => copy_frame(&frame, buffer),

            None => Err(io::ErrorKind::WouldBlock.into()),
        }
    }
}

/// Copies a complete candidate frame into the caller's buffer.
fn copy_frame(frame: &[u8], buffer: &mut [u8]) -> io::Result<usize> {
    if frame.len() > buffer.len() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Receive buffer is too small",
        ));
    }

    buffer[..frame.len()].copy_from_slice(frame);

    Ok(frame.len())
}
