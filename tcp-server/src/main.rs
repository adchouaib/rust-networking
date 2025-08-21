use std::{
    io::Write,
    net::{TcpListener, TcpStream},
};

const SERV_ADDR: &str = "127.0.0.1:7878";

fn main() -> std::io::Result<()> {
    let listener = launch_tcp_server(&SERV_ADDR);

    accept_connections(&listener);

    Ok(())
}

fn launch_tcp_server(addr: &str) -> TcpListener {
    let listener = TcpListener::bind(&addr).unwrap();
    println!("Server listening on {}", SERV_ADDR);

    return listener;
}

fn accept_connections(listener: &TcpListener) {
    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                println!("New client connected!");
                respond_to_client(&mut stream);
            }
            Err(e) => {
                eprintln!("Connection failed: {}", e);
            }
        }
    }
}

fn respond_to_client(stream: &mut TcpStream) {
    if let Err(e) = stream.write_all(b"Hello, client!\n") {
        eprintln!("Failed to send message: {}", e);
    }
}
