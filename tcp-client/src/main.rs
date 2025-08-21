use std::{
    io::{Read, Write},
    net::TcpStream,
};

const SERV_ADDR: &str = "127.0.0.1:7878";

fn main() -> std::io::Result<()> {
    let mut stream = connect_to_server(&SERV_ADDR);

    stream.write_all(b"Hello from client!").unwrap();

    read_server_response(&mut stream);

    Ok(())
}

fn connect_to_server(addr: &str) -> TcpStream {
    let stream = TcpStream::connect(&addr).unwrap();
    println!("Connected to server!");

    return stream;
}

fn read_server_response(stream: &mut TcpStream) {
    let mut buffer = [0; 128];
    let n = stream.read(&mut buffer).unwrap();
    let response = String::from_utf8_lossy(&buffer[..n]);

    println!("Received from server: {}", response);
}
