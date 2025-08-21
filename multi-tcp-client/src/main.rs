use std::{
    io::{Read, Write},
    net::TcpStream,
};

const SERV_ADDR: &str = "127.0.0.1:7878";

fn main() -> std::io::Result<()> {
    let mut stream = connect_to_server(SERV_ADDR);

    stream.write_all(b"ping!").unwrap();

    read_server_response(&mut stream);

    Ok(())
}

fn connect_to_server(addr: &str) -> TcpStream {
    let stream = TcpStream::connect(&addr).unwrap();
    println!("Connected to server");

    return stream;
}

fn read_server_response(stream: &mut TcpStream) {
    let mut buffer = [0; 512];
    let n = stream.read(&mut buffer).unwrap();
    println!("Server replied: {}", String::from_utf8_lossy(&buffer[..n]));
}
