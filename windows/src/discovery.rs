//! Responde al teléfono cuando busca la PC en la red Wi-Fi.

use std::net::UdpSocket;
use std::thread;

pub const DISCOVERY_PORT: u16 = 50006;
const QUESTION: &[u8] = b"DROIDMIC_DISCOVER";
const ANSWER: &str = "DROIDMIC_HERE|";

pub fn start() {
    match UdpSocket::bind(("0.0.0.0", DISCOVERY_PORT)) {
        Ok(socket) => {
            let name = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "PC".into());
            thread::spawn(move || serve(socket, name));
        }
        Err(e) => eprintln!("Búsqueda automática no disponible: {e}"),
    }
}

fn serve(socket: UdpSocket, name: String) {
    let reply = format!("{ANSWER}{name}");
    let mut buffer = [0u8; 64];
    loop {
        // Un error aislado (o un datagrama enorme) no debe apagar la búsqueda.
        match socket.recv_from(&mut buffer) {
            Ok((len, from)) if &buffer[..len] == QUESTION => {
                let _ = socket.send_to(reply.as_bytes(), from);
            }
            Ok(_) => {}
            Err(_) => thread::sleep(std::time::Duration::from_millis(100)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn answers_only_the_question() {
        let server = UdpSocket::bind("127.0.0.1:0").unwrap();
        let address = server.local_addr().unwrap();
        thread::spawn(move || serve(server, "MI-PC".into()));
        let client = UdpSocket::bind("127.0.0.1:0").unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(1)))
            .unwrap();
        client.send_to(&[0u8; 500], address).unwrap();
        client.send_to(b"otra cosa", address).unwrap();
        client.send_to(QUESTION, address).unwrap();
        let mut buffer = [0u8; 64];
        let len = client.recv(&mut buffer).unwrap();
        assert_eq!(&buffer[..len], b"DROIDMIC_HERE|MI-PC");
    }
}
