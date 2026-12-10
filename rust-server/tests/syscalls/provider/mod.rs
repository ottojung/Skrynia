use self::serve::serve;
use std::net::TcpListener;

#[derive(Default)]
pub(super) struct Discovery {
    pub status: u16,
    pub body: String,
    pub version: Option<String>,
    pub reply: Vec<u8>,
    pub request: Option<Vec<u8>>,
    pub expected_path: Option<String>,
    pub response_headers: Vec<String>,
    pub response_chunk_extension: Option<String>,
    pub response_trailers: Option<Vec<String>>,
}

pub(super) struct Provider {
    pub url: String,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Provider {
    pub fn join(mut self) {
        if let Some(thread) = self.thread.take() {
            thread.join().unwrap();
        }
    }
}

pub(super) fn start(discovery: Discovery, connections: usize) -> Provider {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    let thread = std::thread::spawn(move || {
        for stream in listener.incoming().take(connections) {
            let mut socket = stream.unwrap();
            socket
                .set_read_timeout(Some(std::time::Duration::from_secs(2)))
                .unwrap();
            serve(&mut socket, &discovery);
        }
    });
    Provider {
        url,
        thread: Some(thread),
    }
}

mod data;
mod reply;
mod serve;
pub(super) use data::{DOUBLE, wire};
