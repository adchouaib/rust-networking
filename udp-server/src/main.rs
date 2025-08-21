use std::net::UdpSocket;

const SERVER_ADDR: &str = "127.0.0.1:2727";

fn main() {
    let socket = connect_to_socket(&SERVER_ADDR);

    loop {
        let source = listen_from_src(&socket);
        responde_to_src(&socket, &source);
    }
}

fn connect_to_socket(addr: &str) -> UdpSocket {
    let socket = UdpSocket::bind(&addr).unwrap();
    println!("UDP server listening on {}", SERVER_ADDR);

    return socket;
}

fn listen_from_src(socket: &UdpSocket) -> std::net::SocketAddr {
    let mut buf = [0; 1024];

    let (amt, src) = socket.recv_from(&mut buf).unwrap();
    let msg = String::from_utf8_lossy(&buf[..amt]);

    println!("Received '{}' from {}", msg, src);

    return src;
}

fn responde_to_src(socket: &UdpSocket, source: &std::net::SocketAddr) {
    socket.send_to(b"pong", source).unwrap();
    println!("Replied with 'pong'");
}
