use std::net::UdpSocket;

const CLIENT_ADDR: &str = "127.0.0.1:2728";
const SERVER_ADDR: &str = "127.0.0.1:2727";

fn main() -> std::io::Result<()> {
    let socket = connect_to_socket(&CLIENT_ADDR);

    socket
        .connect(SERVER_ADDR)
        .expect("connect function failed");

    socket.send(b"ping").unwrap();

    read_server_response(&socket);
    Ok(())
}

fn connect_to_socket(addr: &str) -> UdpSocket {
    let socket = UdpSocket::bind(&addr).unwrap();
    return socket;
}

fn read_server_response(socket: &UdpSocket) {
    let mut buf = [0; 1024];
    let (amt, _src) = socket.recv_from(&mut buf).unwrap();
    let reply = String::from_utf8_lossy(&buf[..amt]);

    println!("Received from server: {}", reply);
}
