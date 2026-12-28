use futures::stream::StreamExt;
use rust_pty::unix::UnixPtySystem;
use rust_pty::{ExitStatus, PtyConfig, PtySystem};
use rustix::fd::AsFd;
use rustix::termios::{self, Termios, Winsize};
use std::fmt::{Debug, Write};
use std::process::ExitCode;
use tokio::fs::File;
use tokio::io::{self, AsyncReadExt, AsyncWriteExt};
use tokio_util::bytes::BytesMut;
use tokio_util::codec::{Encoder, Framed, FramedRead, FramedWrite};
use tokio_util::io::simplex;
use utf8_tokio::Utf8Codec;

use crate::message::{EOT, MessageCodec};
mod command;
mod data;
mod ibm;
mod message;

static WINSIZE: Winsize = Winsize {
    ws_row: 24,
    ws_col: 80,
    ws_xpixel: 8,
    ws_ypixel: 15,
};

fn configure_ibm<Fd: AsFd>(ibm_tty: Fd) -> io::Result<Option<Termios>> {
    if termios::isatty(&ibm_tty) {
        let mut ibm_termios = termios::tcgetattr(&ibm_tty)?;
        let original = ibm_termios.clone();
        ibm_termios.make_raw();
        ibm_termios.set_speed(19200)?;
        ibm_termios.input_modes.insert(termios::InputModes::IXOFF);
        ibm_termios.input_modes.insert(termios::InputModes::IXON);
        ibm_termios.input_modes.remove(termios::InputModes::IUTF8);
        ibm_termios
            .control_modes
            .insert(termios::ControlModes::CRTSCTS);
        ibm_termios.control_modes.insert(termios::ControlModes::CS8);
        termios::tcsetattr(&ibm_tty, termios::OptionalActions::Now, &ibm_termios)?;
        termios::tcsetwinsize(&ibm_tty, WINSIZE)?;
        Ok(Some(original))
    } else {
        Ok(None)
    }
}

struct FormatSink;
impl<T: Debug> Encoder<T> for FormatSink {
    type Error = io::Error;

    fn encode(&mut self, item: T, dst: &mut BytesMut) -> Result<(), Self::Error> {
        dst.write_str(&format!("{item:?}\n"))
            .map_err(|e| io::Error::new(std::io::ErrorKind::InvalidData, e))
    }
}

struct SplitStream<T: AsyncReadExt> {
    inner: T,
    sender_a: simplex::Sender,
    sender_b: simplex::Sender,
}

impl<T: AsyncReadExt + std::marker::Unpin> SplitStream<T> {
    async fn split_stream(inner: T) -> (SplitStream<T>, simplex::Receiver, simplex::Receiver) {
        let (sender_a, receive_a) = simplex::new(1024);
        let (sender_b, receive_b) = simplex::new(1024);
        (
            SplitStream {
                inner,
                sender_a,
                sender_b,
            },
            receive_a,
            receive_b,
        )
    }

    async fn run(&mut self) -> io::Result<()> {
        let byte = self.inner.read_u8().await?;
        self.sender_a.write_u8(byte.clone()).await?;
        self.sender_b.write_u8(byte.clone()).await?;
        Ok(())
    }
}

#[tokio::main]
async fn main() -> rust_pty::error::Result<ExitCode> {
    main_nolog().await
}

async fn main_log() -> rust_pty::error::Result<ExitCode> {
    let cmd_logfile = "ibm_cmd.log";
    let msg_logfile = "ibm_msg.log";

    // IBM is the controlling terminal
    let orig_termios: Option<Termios> = configure_ibm(&io::stdin())?;

    // Broadcast the stdin contents to the log and the pty
    let (mut split, ibm_in, cmd_in) = SplitStream::split_stream(io::stdin()).await;
    tokio::spawn(async move {
        loop {
            split.run().await.unwrap()
        }
    });

    // IBM data encoded to UTF8
    let ibm_src = FramedRead::new(ibm_in, ibm::IbmCodec::new());

    // Command parsing and logging
    let cmd_src = FramedRead::new(cmd_in, command::CommandCodec);
    let cmd_log = File::create(cmd_logfile).await?;
    let cmd_sink = FramedWrite::new(cmd_log, FormatSink);
    tokio::spawn(cmd_src.forward(cmd_sink));

    // Child process is UTF-8
    let config = PtyConfig::builder()
        .window_size(80, 24)
        .new_session(true)
        .build();
    let (master, mut child) = UnixPtySystem::spawn_shell(&config).await?;
    let (pty_sink, pty_src) = Framed::new(master, Utf8Codec).split();

    // Write to pty
    tokio::spawn(ibm_src.forward(pty_sink));

    let (pty_out, ibm_out) = simplex::new(1024);
    let ibm_sink = FramedWrite::new(pty_out, ibm::IbmCodec::new());
    tokio::spawn(pty_src.forward(ibm_sink));

    // Broadcast the decoded pty stdout to the log and the tty
    let (mut split_out, mut tty_out, msg_out) = SplitStream::split_stream(ibm_out).await;
    tokio::spawn(async move {
        loop {
            split_out.run().await.unwrap()
        }
    });

    // Log messages
    let msg_codec: MessageCodec<true, EOT> = MessageCodec::new();
    let msg_src = FramedRead::new(msg_out, msg_codec);
    let msg_log = File::create(msg_logfile).await?;
    let msg_sink = FramedWrite::new(msg_log, FormatSink);
    tokio::spawn(msg_src.forward(msg_sink));

    // Write to stdout
    let mut stdout = io::stdout();
    tokio::spawn(async move { io::copy(&mut tty_out, &mut stdout).await });

    let child_status = child.wait().await?;

    // Reset the tty to the original termios settings
    if let Some(orig) = orig_termios {
        termios::tcsetattr(&io::stdin(), termios::OptionalActions::Now, &orig)?;
    }

    match child_status {
        ExitStatus::Exited(code) => Ok(ExitCode::from(code as u8)),
        ExitStatus::Signaled(_) => Ok(ExitCode::FAILURE),
    }
}

async fn main_nolog() -> rust_pty::error::Result<ExitCode> {
    // IBM is the controlling terminal
    let orig_termios: Option<Termios> = configure_ibm(&io::stdin())?;

    // IBM data encoded to UTF8
    let ibm_src = FramedRead::new(io::stdin(), ibm::IbmCodec::new());

    // Child process is UTF-8
    let config = PtyConfig::builder()
        .window_size(80, 24)
        .new_session(true)
        .build();
    let (master, mut child) = UnixPtySystem::spawn_shell(&config).await?;
    let (pty_sink, pty_src) = Framed::new(master, Utf8Codec).split();

    // Write to pty
    tokio::spawn(ibm_src.forward(pty_sink));

    let ibm_sink = FramedWrite::new(io::stdout(), ibm::IbmCodec::new());
    tokio::spawn(pty_src.forward(ibm_sink));

    let child_status = child.wait().await?;

    // Reset the tty to the original termios settings
    if let Some(orig) = orig_termios {
        termios::tcsetattr(&io::stdin(), termios::OptionalActions::Now, &orig)?;
    }

    match child_status {
        ExitStatus::Exited(code) => Ok(ExitCode::from(code as u8)),
        ExitStatus::Signaled(_) => Ok(ExitCode::FAILURE),
    }
}
