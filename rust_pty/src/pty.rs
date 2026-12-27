// #![allow(unused)]
// use futures::prelude::*;
// use futures::stream::StreamExt;
// use rustix::fd::{AsFd, OwnedFd};
// use rustix::fd::{AsRawFd, RawFd};
// use rustix::termios::{self, Termios, Winsize};
// use rustix_openpty::*;
// use std::io::{Stderr, Stdin, Stdout};
// use std::process::ExitStatus;
// use tokio::io;
// use tokio::io::unix::AsyncFd;
// use tokio::io::{AsyncReadExt, AsyncWriteExt};
// use tokio::process::{self, Command, Child};
// use tokio_util::codec::{Framed, FramedRead, FramedWrite};
// use utf8_tokio::Utf8Codec;

// trait CommandPty {
//     // fn spawn_pty(&mut self, termios: Option<&Termios>, winsize: Option<&Winsize>) -> io::Result<(AsyncFd, Child)>;
//     fn spawn_login_tty(&mut self, termios: Option<&Termios>, winsize: Option<&Winsize>) -> io::Result<(AsyncFd, Child)>;
// }

// impl CommandPty for Command {
//     fn spawn_login_tty(&mut self, termios: Option<&Termios>, winsize: Option<&Winsize>) -> io::Result<(AsyncFd, Child)> {
//         let pty = openpty(termios, winsize)?;
//         let (mut master, mut child) = (pty.controller, pty.user);
//         self.pre_exec(move || {
//             // should be in the context of the child process
//             Ok(login_tty(child)?)
//         }).spawn()?;
//         let async_master = AsyncFd::register(master)?;
//     }
// }
