use std::{
    io::{BufRead, BufReader, Write},
    os::unix::net::{UnixListener, UnixStream},
    path::Path,
    sync::mpsc,
    thread,
    time::Duration,
};

use anyhow::Context;
use serde::{Deserialize, Serialize};

use crate::state::Tab;

const PATIENCE: Duration = Duration::from_secs(5);

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Request {
    Show,
    Reload,
    View,
    Select(String),
    Tab(Tab),
    Find(String),
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct View {
    pub tab: Tab,
    pub selected: Option<String>,
    pub words: String,
}

pub type Reply = Result<View, String>;

pub struct Call {
    pub request: Request,
    pub answer: mpsc::Sender<Reply>,
}

pub fn send(socket: &Path, request: &Request) -> anyhow::Result<Option<View>> {
    let Ok(mut stream) = UnixStream::connect(socket) else { return Ok(None) };
    stream.set_read_timeout(Some(PATIENCE))?;
    serde_json::to_writer(&mut stream, request)?;
    stream.write_all(b"\n")?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).context("the window did not answer")?;
    let reply: Reply = serde_json::from_str(&line).context("the window did not answer")?;
    reply.map(Some).map_err(anyhow::Error::msg)
}

pub fn listen(socket: &Path) -> anyhow::Result<async_channel::Receiver<Call>> {
    match std::fs::remove_file(socket) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error.into()),
        _ => {}
    }
    let listener = UnixListener::bind(socket).with_context(|| socket.display().to_string())?;
    let (sender, receiver) = async_channel::unbounded();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let sender = sender.clone();
            thread::spawn(move || answer(stream, &sender));
        }
    });
    Ok(receiver)
}

fn answer(mut stream: UnixStream, sender: &async_channel::Sender<Call>) -> anyhow::Result<()> {
    stream.set_read_timeout(Some(PATIENCE))?;
    let mut line = String::new();
    BufReader::new(stream.try_clone()?).read_line(&mut line)?;
    let reply: Reply = match serde_json::from_str(&line) {
        Ok(request) => {
            let (answer, reply) = mpsc::channel();
            sender.send_blocking(Call { request, answer })?;
            reply.recv_timeout(PATIENCE)?
        }
        Err(error) => Err(error.to_string()),
    };
    serde_json::to_writer(&mut stream, &reply)?;
    stream.write_all(b"\n")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carries_requests_and_refusals() {
        let folder = std::env::temp_dir().join(format!("board-link-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let socket = folder.join("window.sock");
        assert!(send(&socket, &Request::View).unwrap().is_none());
        let calls = listen(&socket).unwrap();
        thread::spawn(move || {
            while let Ok(call) = calls.recv_blocking() {
                let reply = match call.request {
                    Request::Select(key) => Err(format!("{key} is not on the board")),
                    Request::Find(words) => Ok(View { words, ..View::default() }),
                    _ => Ok(View::default()),
                };
                call.answer.send(reply).unwrap();
            }
        });
        assert_eq!(send(&socket, &Request::Find("price".into())).unwrap().unwrap().words, "price");
        let refusal = send(&socket, &Request::Select("SHOP-9".into())).unwrap_err();
        assert_eq!(refusal.to_string(), "SHOP-9 is not on the board");
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
