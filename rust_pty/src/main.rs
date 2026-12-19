#![allow(unused)]
use futures::prelude::*;
use futures::stream::StreamExt;
// use rustix::fd::{AsFd, OwnedFd};
// use rustix::fd::{AsRawFd, RawFd};
// use rustix::fs::{openat, Mode, OFlags, RawDir, CWD};
// use rustix::io::fcntl_dupfd_cloexec;
// use rustix::stdio::{dup2_stderr, dup2_stdin, dup2_stdout};
use rust_pty::unix::{UnixPtySystem, UnixPtyMaster, UnixPtyChild};
// use rustix_openpty::{Pty, login_tty, openpty};
use rust_pty::{PtyError, PtySystem, PtyConfig};
// use rustix::termios::{self, Termios, Winsize};
use std::io::{Stderr, Stdin, Stdout};
use tokio::io;
use tokio::io::unix::AsyncFd;
use tokio::process::{self, Command, Child};
use tokio_util::codec::{Framed, FramedRead, FramedWrite};
use utf8_tokio::Utf8Codec;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
mod ibm;
mod message;
mod data;
mod commands;

// static WINSIZE: Winsize = Winsize { ws_row: 24, ws_col: 80, ws_xpixel: 8, ws_ypixel: 16 };

// fn config_ibm_termios(term: &mut Termios) {
//     term.make_raw();
//     term.set_speed(19200);
//     term.input_modes.insert(termios::InputModes::IXOFF);
//     term.input_modes.insert(termios::InputModes::IXON);
//     term.input_modes.remove(termios::InputModes::IUTF8);
//     term.control_modes.insert(termios::ControlModes::CRTSCTS);
//     term.control_modes.insert(termios::ControlModes::CS8);

// }

// fn config_pty_termios(term: &mut Termios) {
//     term.set_speed(19200);
//     term.input_modes.insert(termios::InputModes::IXOFF);
//     term.input_modes.insert(termios::InputModes::IXON);
//     term.input_modes.insert(termios::InputModes::IUTF8);
//     term.control_modes.insert(termios::ControlModes::CS8);
// }

// fn configure_ibm<Fd: AsFd>(ibm_tty: Fd) -> io::Result<Option<Termios>> {
//     if termios::isatty(&ibm_tty) {
//         let mut ibm_termios = termios::tcgetattr(&ibm_tty)?;
//         let original = ibm_termios.clone();
//         config_ibm_termios(&mut ibm_termios);
//         termios::tcsetattr(&ibm_tty, termios::OptionalActions::Now, &ibm_termios);
//         termios::tcsetwinsize(&ibm_tty, WINSIZE);
//         Ok(Some(original))
//     } else {
//         Ok(None)
//     }
// }

// fn configure_pty<Fd: AsFd>(pty_tty: Fd) -> io::Result<()> {
//     let mut pty_termios = termios::tcgetattr(&pty_tty)?;
//     let original = pty_termios.clone();
//     config_pty_termios(&mut pty_termios);
//     termios::tcsetattr(&pty_tty, termios::OptionalActions::Now, &pty_termios);
//     termios::tcsetwinsize(&pty_tty, WINSIZE);
//     Ok(())
// }

#[tokio::main]
async fn main() -> Result<(), PtyError> {
    // IBM is the controlling terminal
    let ibm_tty = io::stdin();
    // let orig_termios: Option<Termios> = configure_ibm(&ibm_tty)?;
    let ibm_src = FramedRead::new(ibm_tty, ibm::IbmCodec::new());
    let ibm_sink = FramedWrite::new(io::stdout(), ibm::IbmCodec::new());

    // Child process is UTF-8
    let config = PtyConfig::builder()
        // .window_size(WINSIZE.ws_col, WINSIZE.ws_row)
        .new_session(true)
        .controlling_terminal(true)
        .build();
    let (mut master, mut child) = UnixPtySystem::spawn_shell(&config).await?;
    // let pty = Command::new("/bin/zsh").spawn_login_pty()?;
    // configure_pty(Box::pin(&child));
    let (pty_sink, pty_src) = Framed::new(master, Utf8Codec).split();
    tokio::spawn(ibm_src.forward(pty_sink));
    tokio::spawn(pty_src.forward(ibm_sink));

    child.wait().await?;

    // Reset the tty to the original termios settings
    // if let Some(orig) = orig_termios {
    //     termios::tcsetattr(&io::stdin(),
    //                        termios::OptionalActions::Now,
    //                        &orig)?;
    // }
    Ok(())
}
