use std::{
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
};

use anyhow::anyhow;
use polling::{Event, Events, Poller};
use rand::RngCore;

struct Client {
    id: u32,
    stream: TcpStream,
}
impl Client {
    fn new(id: u32, stream: TcpStream) -> Self {
        Self { id, stream }
    }
}

fn handle_client(id: usize, poller: &Poller, clients: &mut Vec<Client>) -> anyhow::Result<()> {
    let mut buffer = String::new();
    let client = &mut clients[id];
    poller.modify(&client.stream, Event::readable(id))?;

    let mut buf_reader = BufReader::new(&client.stream);
    match buf_reader.read_line(&mut buffer) {
        Ok(_) => {
            let self_id = client.id;
            let msg = format!("{}: {}", self_id, buffer);
            for receiver in clients.iter_mut() {
                if receiver.id != self_id {
                    receiver.stream.write_all(msg.as_bytes())?;
                }
            }
            Ok(())
        }
        Err(why) => {
            eprintln!("Error: {}", why);
            Err(anyhow!("Failed to read line: {}", why))
        }
    }
}

fn poll(socket: TcpListener) -> anyhow::Result<()> {
    // TODO: Add server to clients as 0 element, it will also be its key
    let mut clients: Vec<Client> = Vec::new();
    let serv_key = 1489;
    let poller = Poller::new()?;
    unsafe {
        poller.add(&socket, Event::readable(serv_key))?;
    }
    let mut rng = rand::rng();
    let mut events = Events::new();
    loop {
        events.clear();
        poller.wait(&mut events, None)?;
        for ev in events.iter() {
            if ev.key == serv_key {
                match socket.accept() {
                    Ok((client, _)) => {
                        client.set_nonblocking(true)?;
                        unsafe {
                            poller.add(&client, Event::readable(clients.len()))?;
                        }
                        clients.push(Client::new(rng.next_u32(), client));
                    }
                    Err(why) => {
                        eprintln!("Could not accept new client: {}", why);
                    }
                }
                poller.modify(&socket, Event::readable(serv_key))?;
            } else {
                if let Err(why) = handle_client(ev.key, &poller, &mut clients) {
                    eprintln!("Error handling client: {}", why);
                }
            }
        }
    }
}

fn main() {
    let serv_addr = "0.0.0.0:14999";
    let socket = TcpListener::bind(serv_addr).expect("womp womp");
    socket.set_nonblocking(true).expect("why would it panic");
    if let Err(why) = poll(socket) {
        eprintln!("Damn polling failed: {}", why);
    }
}
