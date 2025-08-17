use std::{io::{Read, Write}, net::{SocketAddr, TcpListener, TcpStream}, sync::{Arc, Mutex}};


// 1. Store all clients
// 2. Once a client sends to server, send the message to everyone besides him

fn main() {
    let clients: Arc<Mutex<Vec<TcpStream>>>  = Arc::new(Mutex::new(Vec::new()));
    let serv_addr = "0.0.0.0:14888";

    // Create and bind socket
    let socket = TcpListener::bind(serv_addr).unwrap();

    // Poll clients for incoming message

    loop {
        // Store clients
        let (client, _): (std::net::TcpStream, std::net::SocketAddr) = socket.accept().unwrap();
        clients.lock().unwrap().push(client.try_clone().unwrap());
        let clients = Arc::clone(&clients);
        std::thread::spawn(move || {
            // handle errors
            let mut client = client;
            loop {
                let mut buffer = [0u8; 1024];
                let rd_bytes = client.read(&mut buffer).unwrap();
                
                let clients = clients.as_ref().lock().unwrap();

                let msg = format!("{:?}: {}", std::thread::current().id(), String::from_utf8_lossy(&buffer[0..rd_bytes]));
                for mut client in clients.iter() {
                    client.write_all(msg.as_bytes()).unwrap();
                }
            }
        });
    }
}
