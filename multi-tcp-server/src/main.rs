use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
};

use multi_tcp_server::thread_pool::ThreadPool;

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
    let thread_pool = ThreadPool::new(4);

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                println!("New client connected: {}", stream.peer_addr().unwrap());
                thread_pool.execute(|| {
                    handle_client(stream);
                });
            }
            Err(e) => {
                eprintln!("Connection failed: {}", e);
            }
        }
    }
}

fn handle_client(mut stream: TcpStream) {
    let mut buffer = [0; 512];
    loop {
        let bytes_read = match stream.read(&mut buffer) {
            Ok(0) => {
                println!("Client disconnected.");
                return;
            }
            Ok(n) => n,
            Err(e) => {
                eprintln!("Error reading from client: {}", e);
                return;
            }
        };

        let msg = String::from_utf8_lossy(&buffer[..bytes_read]);
        println!("Received: {}", msg);

        stream.write_all(b"pong").unwrap();
    }
}
