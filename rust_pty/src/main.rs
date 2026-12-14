#![allow(unused)]
use std::clone::Clone;
use std::process::ExitStatus;
use futures::stream::StreamExt;
use futures::prelude::*;
use rust_pty::unix::UnixPtySystem;
use rust_pty::{PtyConfig, PtyError, PtySystem};
use tokio::fs::File;
use tokio::io::{self, AsyncReadExt};
use tokio_util::codec::{BytesCodec, Framed, FramedRead, FramedWrite};
use utf8_tokio::Utf8Codec;
use tokio::time::{sleep, Duration};

mod ibm;
use crate::ibm::IbmCodec;

#[tokio::main]
async fn main() -> Result<(), PtyError> {
    let log = false;
    let pty_in_log = "/home/yashton/.config/dotfiles/pty_in.log";
    let pty_out_log = "/home/yashton/.config/dotfiles/pty_out.log";
    let ibm_in_log = "/home/yashton/.config/dotfiles/ibm_in.log";
    let ibm_out_log = "/home/yashton/.config/dotfiles/ibm_out.log";

    // IBM is the controlling terminal
    // Child process is UTF-8
    let config = PtyConfig::builder()
        .window_size(80, 24)
        .new_session(true)
        .controlling_terminal(true)
        .build();
    let (master, mut child) = UnixPtySystem::spawn_shell(&config).await?;

    if log {
        // Raw data incoming from terminal
        let ibm_src = FramedRead::new(io::stdin(), BytesCodec::new());
        let ibm_in_log_sink = FramedWrite::new(File::create(ibm_in_log).await?, BytesCodec::new());
        tokio::spawn(ibm_src.forward(ibm_in_log_sink));

        // Translated into UTF-8
        let ibm_in_log_src = FramedRead::new(File::open(ibm_in_log).await?, ibm::IbmCodec::new());
        let pty_in_log_sink = FramedWrite::new(File::create(ibm_in_log).await?, ibm::IbmCodec::new());
        tokio::spawn(ibm_in_log_src.forward(pty_in_log_sink));

        // Transfer UTF-8 to child process
        let (pty_sink, pty_src) = Framed::new(master, Utf8Codec).split();

        let pty_in_log_src = FramedRead::new(File::open(pty_in_log).await?, Utf8Codec);
        tokio::spawn(pty_in_log_src.forward(pty_sink));

        // Raw UTF8 from child process
        let pty_out_log_sink = FramedWrite::new(File::create(pty_out_log).await?, Utf8Codec);
        tokio::spawn(pty_src.forward(pty_out_log_sink));

        // Translated from UTF-8
        let pty_out_log_src = FramedRead::new(File::open(pty_out_log).await?, ibm::IbmCodec::new());
        let ibm_out_log_sink = FramedWrite::new(File::create(ibm_out_log).await?, ibm::IbmCodec::new());
        tokio::spawn(pty_out_log_src.forward(ibm_out_log_sink));

        // Transfer data terminal
        let ibm_out_log_src = FramedRead::new(File::open(ibm_out_log).await?, BytesCodec::new());
        let ibm_sink = FramedWrite::new(File::create(ibm_out_log).await?, BytesCodec::new());
        tokio::spawn(ibm_out_log_src.forward(ibm_sink));
    } else {
        let ibm_src = FramedRead::new(io::stdin(), ibm::IbmCodec::new());
        let (pty_sink, pty_src) = Framed::new(master, Utf8Codec).split();
        let ibm_sink = FramedWrite::new(io::stdout(), ibm::IbmCodec::new());
        tokio::spawn(ibm_src.forward(pty_sink));
        tokio::spawn(pty_src.forward(ibm_sink));
    }

    let exit = child.wait().await;
    exit.map( |_| ())
}
