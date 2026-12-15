#![allow(unused)]
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use crossterm::tty::IsTty;
use std::os::fd::{AsFd, AsRawFd};
use std::process::ExitStatus;
use futures::stream::StreamExt;
use futures::prelude::*;
use rust_pty::unix::UnixPtySystem;
use rust_pty::{PtyConfig, PtyError, PtySystem};
use termios::*;
use termios::os::linux::{CRTSCTS, IUTF8};
use tokio::io;
use tokio_util::codec::{Framed, FramedRead, FramedWrite};
use utf8_tokio::Utf8Codec;

mod ibm;
use crate::ibm::IbmCodec;

#[tokio::main]
async fn main() -> Result<(), PtyError> {
    // IBM is the controlling terminal
    if io::stdin().is_tty() {
        enable_raw_mode();
        let mut ibm_termios = Termios::from_fd(io::stdin().as_raw_fd()).unwrap();
        cfsetispeed(&mut ibm_termios, B19200);
        cfsetospeed(&mut ibm_termios, B19200);
        ibm_termios.c_cflag |= CRTSCTS | CS8;
        ibm_termios.c_iflag |= IXOFF | IXON;
        ibm_termios.c_iflag &= !IUTF8;
    }

    let ibm_src = FramedRead::new(io::stdin(), ibm::IbmCodec::new());
    let ibm_sink = FramedWrite::new(io::stdout(), ibm::IbmCodec::new());

    // Child process is UTF-8
    let config = PtyConfig::builder()
        .window_size(80, 24)
        .new_session(true)
        .controlling_terminal(true)
        .build();
    let (master, mut child) = UnixPtySystem::spawn_shell(&config).await?;
    if master.is_tty() {
        let mut pty_termios = Termios::from_fd(master.as_raw_fd()).unwrap();
        cfsetispeed(&mut pty_termios, B19200);

        cfsetospeed(&mut pty_termios, B19200);

        pty_termios.c_cflag |= CS8;
        pty_termios.c_iflag |= IXOFF | IXON;
        pty_termios.c_iflag |= IUTF8;
    }
    let (pty_sink, pty_src) = Framed::new(master, Utf8Codec).split();

    tokio::spawn(ibm_src.forward(pty_sink));
    tokio::spawn(pty_src.forward(ibm_sink));

    child.wait().await?;

    disable_raw_mode();
    // TODO status code
    Ok(())
}
