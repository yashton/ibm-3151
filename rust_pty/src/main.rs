use std::process::ExitStatus;
use futures::stream::StreamExt;
use rust_pty::unix::UnixPtySystem;
use rust_pty::{PtyConfig, PtyError, PtySystem};
use tokio::fs::File;
use tokio::io::{self, AsyncReadExt};
use tokio_util::codec::{Framed, FramedRead, FramedWrite};
use utf8_tokio::Utf8Codec;
mod ibm;

#[tokio::main]
async fn main() -> Result<(), PtyError> {

    // IBM is the controlling terminal
    let ibm_dec = ibm::IbmCodec::new();
    let ibm_src = FramedRead::new(io::stdin(), ibm_dec);

    let ibm_enc = ibm::IbmCodec::new();
    let ibm_sink = FramedWrite::new(io::stdout(), ibm_enc);

    // Child process is UTF-8
    let utf8 = Utf8Codec;
    let config = PtyConfig::default();
    let (master, mut child) = UnixPtySystem::spawn_shell(&config).await?;
    let (pty_sink, pty_src) = Framed::new(master, utf8).split();
    tokio::spawn(ibm_src.forward(pty_sink));
    tokio::spawn(pty_src.forward(ibm_sink));

    let exit = child.wait().await;
    exit.map( |_| ())
}
