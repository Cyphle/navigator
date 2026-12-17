//! A local HTTP server on an ephemeral port that answers every request with one canned JSON
//! response and records the paths it receives.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;

pub(crate) struct StubNavigator {
    port: u16,
    received_paths: Arc<Mutex<Vec<String>>>,
}

impl StubNavigator {
    pub(crate) fn start(status: u16, reason: &str, body: &str) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("stub binds");
        let port = listener.local_addr().unwrap().port();
        let received_paths = Arc::new(Mutex::new(Vec::new()));
        let answer = format!(
            "HTTP/1.1 {status} {reason}\r\ncontent-type: application/json\r\n\
             content-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        );
        let recorded = Arc::clone(&received_paths);
        thread::spawn(move || {
            for stream in listener.incoming() {
                let (mut stream, answer, recorded) =
                    (stream.unwrap(), answer.clone(), Arc::clone(&recorded));
                thread::spawn(move || {
                    let mut buffer = [0u8; 4096];
                    let read = stream.read(&mut buffer).unwrap_or(0);
                    let request = String::from_utf8_lossy(&buffer[..read]);
                    if let Some(path) = request.split_whitespace().nth(1) {
                        recorded.lock().unwrap().push(path.to_owned());
                    }
                    let _ = stream.write_all(answer.as_bytes());
                });
            }
        });
        Self {
            port,
            received_paths,
        }
    }

    pub(crate) fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    pub(crate) fn received_paths(&self) -> Vec<String> {
        self.received_paths.lock().unwrap().clone()
    }
}
