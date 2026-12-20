use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::time::Duration;

use super::Transport;

/// A bidirectional UDP transport for Ethernet communication.
///
/// Encapsulates a UDP socket and a remote endpoint, providing
/// an interface for sending and receiving raw binary data.
///
/// This transport is independent of the MAVLink protocol and
/// does not perform message serialization or deserialization.
#[derive(Debug)]
pub struct EthernetTransport {
    socket: UdpSocket,
    remote_addr: SocketAddr,
}

impl EthernetTransport {
    /// Creates a new Ethernet transport using a UDP socket.
    ///
    /// Binds the socket to the specified local address and stores
    /// the remote endpoint for outgoing transmissions.
    ///
    /// # Arguments
    ///
    /// * `local_addr` - The local IP address and port to bind to.
    ///   Use `0.0.0.0` to bind to all local IPv4 interfaces.
    ///   Specify port `0` to let the operating system assign
    ///   an available port.
    /// * `remote_addr` - The destination IP address and port
    ///   to which outgoing UDP datagrams are sent.
    ///
    /// # Returns
    ///
    /// A new [`EthernetTransport`] instance.
    ///
    /// # Errors
    ///
    /// Returns an [`io::Error`] if the socket cannot be bound.
    /// Possible causes include:
    ///
    /// - The local port is already in use.
    /// - The specified local IP address is unavailable.
    /// - Insufficient permissions to bind to the address.
    ///
    /// # Examples
    ///
    /// ```
    /// use mavlink_transport::EthernetTransport;
    ///
    /// let transport = EthernetTransport::new(
    ///     "0.0.0.0:0".parse().unwrap(),
    ///     "192.168.10.2:14551".parse().unwrap(),
    /// ).unwrap();
    /// ```
    ///
    /// # Notes
    ///
    /// Creating a UDP socket does not establish a connection
    /// with the remote device or verify that it is reachable.
    pub fn new(local_addr: SocketAddr, remote_addr: SocketAddr) -> io::Result<Self> {
        let socket = UdpSocket::bind(local_addr)?;

        Ok(Self {
            socket,
            remote_addr,
        })
    }

    /// # Arguments
    ///
    /// * `data` - A byte slice containing the data to transmit.
    ///
    /// # Returns
    ///
    /// The number of bytes sent.
    ///
    /// # Errors
    ///
    /// Returns an [`io::Error`] if the datagram cannot be sent.
    /// Possible causes include:
    ///
    /// - The destination network is unreachable.
    /// - The datagram exceeds the maximum supported size.
    /// - The socket's send buffer is unavailable.
    ///
    /// # Notes
    ///
    /// A successful return does not guarantee that the remote
    /// device received the datagram.
    ///
    /// See [`UdpSocket::send_to`] for additional information.
    ///
    /// # Examples
    ///
    /// ```
    /// # use mavlink_transport::EthernetTransport;
    /// # let transport = EthernetTransport::new(
    /// #     "127.0.0.1:0".parse().unwrap(),
    /// #     "127.0.0.1:14551".parse().unwrap(),
    /// # ).unwrap();
    /// let data = [0x01, 0x02, 0x03];
    ///
    /// let bytes_sent = transport.send(&data).unwrap();
    ///
    /// assert_eq!(bytes_sent, data.len());
    /// ```
    pub fn send(&self, data: &[u8]) -> io::Result<usize> {
        self.socket.send_to(data, self.remote_addr)
    }

    /// Receives an incoming UDP datagram.
    ///
    /// Reads a single datagram from the underlying UDP socket
    /// and writes its contents into the provided buffer.
    ///
    /// # Arguments
    ///
    /// * `buffer` - A mutable byte slice into which incoming
    ///   data is written.
    ///
    /// # Returns
    ///
    /// A tuple containing:
    ///
    /// - The number of bytes written into the buffer.
    /// - The source [`SocketAddr`] of the received datagram.
    ///
    /// # Errors
    ///
    /// Returns an [`io::Error`] if the receive operation fails.
    ///
    /// When nonblocking mode is enabled, returns
    /// [`io::ErrorKind::WouldBlock`] if no datagram is available.
    ///
    /// When a read timeout is configured, returns an error
    /// if no datagram arrives before the timeout expires.
    ///
    /// # Blocking Behavior
    ///
    /// This method blocks until a datagram is received unless
    /// nonblocking mode or a read timeout has been configured.
    ///
    /// See [`Self::set_nonblocking`] and
    /// [`Self::set_read_timeout`].
    ///
    /// # Notes
    ///
    /// If the incoming datagram exceeds the buffer's capacity,
    /// excess bytes may be discarded.
    ///
    /// Datagrams may be received from any sender, not only
    /// the configured remote endpoint.
    ///
    /// See [`UdpSocket::recv_from`] for additional information.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use mavlink_transport::EthernetTransport;
    /// # let transport = EthernetTransport::new(
    /// #     "127.0.0.1:0".parse().unwrap(),
    /// #     "127.0.0.1:14551".parse().unwrap(),
    /// # ).unwrap();
    /// let mut buffer = [0u8; 1024];
    ///
    /// let (size, sender) = transport.receive(&mut buffer).unwrap();
    ///
    /// println!("Received {} bytes from {}", size, sender);
    ///
    /// let data = &buffer[..size];
    /// ```
    pub fn receive(&self, buffer: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        self.socket.recv_from(buffer)
    }

    /// Configures the blocking behavior of the UDP socket.
    ///
    /// When nonblocking mode is enabled, socket operations
    /// return immediately rather than waiting for completion
    /// when they cannot proceed.
    ///
    /// # Errors
    ///
    /// Returns an [`io::Error`] if the operating system fails
    /// to configure the socket.
    ///
    /// # Examples
    ///
    /// ```
    /// # use mavlink_transport::EthernetTransport;
    /// # let transport = EthernetTransport::new(
    /// #     "127.0.0.1:0".parse().unwrap(),
    /// #     "127.0.0.1:14551".parse().unwrap(),
    /// # ).unwrap();
    /// transport.set_nonblocking(true).unwrap();
    /// ```
    ///
    /// See [`UdpSocket::set_nonblocking`] for additional
    /// information.
    pub fn set_nonblocking(&self, enabled: bool) -> io::Result<()> {
        self.socket.set_nonblocking(enabled)
    }

    /// Configures the maximum duration for blocking receive
    /// operations.
    ///
    /// Prevents a receive operation from blocking indefinitely
    /// while waiting for incoming data.
    ///
    /// # Arguments
    ///
    /// * `timeout` - The maximum duration to wait for data.
    ///   Pass `None` to disable the read timeout.
    ///
    /// # Errors
    ///
    /// Returns an [`io::Error`] if the operating system fails
    /// to configure the timeout.
    ///
    /// A duration of zero returns an error of kind
    /// [`io::ErrorKind::InvalidInput`].
    ///
    /// # Platform Behavior
    ///
    /// When a read timeout expires, Unix platforms typically
    /// return [`io::ErrorKind::WouldBlock`], while Windows
    /// may return [`io::ErrorKind::TimedOut`].
    ///
    /// # Examples
    ///
    /// ```
    /// # use mavlink_transport::EthernetTransport;
    /// # let transport = EthernetTransport::new(
    /// #     "127.0.0.1:0".parse().unwrap(),
    /// #     "127.0.0.1:14551".parse().unwrap(),
    /// # ).unwrap();
    /// use std::time::Duration;
    ///
    /// // Configure a 100 ms read timeout.
    /// transport
    ///     .set_read_timeout(Some(Duration::from_millis(100)))
    ///     .unwrap();
    ///
    /// // Disable the read timeout.
    /// transport.set_read_timeout(None).unwrap();
    /// ```
    ///
    /// See [`UdpSocket::set_read_timeout`] for additional
    /// information.
    pub fn set_read_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        self.socket.set_read_timeout(timeout)
    }

    /// Returns the local address of the underlying UDP socket.
    ///
    /// Retrieves the IP address and port to which the socket
    /// is currently bound.
    ///
    /// If port `0` was specified during construction, the
    /// returned address contains the port assigned by the
    /// operating system.
    ///
    /// # Returns
    ///
    /// The local [`SocketAddr`] of the UDP socket.
    ///
    /// # Errors
    ///
    /// Returns an [`io::Error`] if the local address cannot
    /// be retrieved from the operating system.
    ///
    /// See [`UdpSocket::local_addr`] for additional information.
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }

    /// Returns the configured remote endpoint.
    ///
    /// Retrieves the destination IP address and port used
    /// by [`Self::send`] for outgoing UDP datagrams.
    ///
    /// # Returns
    ///
    /// The configured remote [`SocketAddr`].
    ///
    /// # Notes
    ///
    /// This method returns the stored destination address.
    /// It does not perform a network operation or verify
    /// that the remote endpoint is reachable.
    pub fn remote_addr(&self) -> SocketAddr {
        self.remote_addr
    }
}

impl Transport for EthernetTransport {
    fn send(&self, data: &[u8]) -> io::Result<usize> {
        EthernetTransport::send(self, data)
    }

    fn receive(&self, buffer: &mut [u8]) -> io::Result<usize> {
        let (size, _) = EthernetTransport::receive(self, buffer)?;

        Ok(size)
    }
}
