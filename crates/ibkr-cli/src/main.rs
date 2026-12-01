//! ibkr-cli — probe harness for a local TWS / IB Gateway instance.
//!
//! First consumer of `ibkr-wire`. Deliberately blocking-I/O and verbose:
//! its job is to interrogate the gateway and our codec, not to be a client.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};

use ibkr_wire::consts::{in_, inbound_msg_name};
use ibkr_wire::frame::read_frame;
use ibkr_wire::{client_hello, decode_envelope, parse_server_hello, start_api, Payload};

/// Live-trading ports we refuse to touch until deliberately unlocked.
const LIVE_PORTS: [u16; 2] = [7496, 4001];

#[derive(Parser)]
#[command(name = "ibkr-cli", about = "Probe a TWS / IB Gateway instance", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Connect, negotiate versions, START_API, and report what comes back.
    Handshake {
        /// Gateway/TWS host.
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        /// Port: 4002 Gateway paper (default), 7497 TWS paper.
        #[arg(long, default_value_t = 4002)]
        port: u16,
        /// Client id for this API session (must be unique per gateway).
        #[arg(long, default_value_t = 100)]
        client_id: i64,
        /// Hex-dump every frame in both directions.
        #[arg(long)]
        dump_frames: bool,
        /// How long to listen for post-START_API traffic, in seconds.
        #[arg(long, default_value_t = 3)]
        listen_secs: u64,
        /// Allow connecting to live-trading ports (7496/4001). Off by default.
        #[arg(long)]
        allow_live: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Handshake { host, port, client_id, dump_frames, listen_secs, allow_live } => {
            if LIVE_PORTS.contains(&port) && !allow_live {
                bail!(
                    "port {port} is a live-trading port; re-run with --allow-live if you really mean it"
                );
            }
            handshake(&host, port, client_id, dump_frames, listen_secs)
        }
    }
}

fn handshake(host: &str, port: u16, client_id: i64, dump: bool, listen_secs: u64) -> Result<()> {
    let addr = format!("{host}:{port}");
    println!("connecting to {addr} ...");
    let mut stream = TcpStream::connect(&addr)
        .with_context(|| format!("TCP connect to {addr} failed — is the gateway running with API enabled?"))?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.set_nodelay(true)?;

    // 1. client hello: magic + version range
    let hello = client_hello(None)?;
    dump_frame(dump, "->", &hello);
    stream.write_all(&hello)?;

    // 2. server hello: one frame, two fields
    let mut buf: Vec<u8> = Vec::with_capacity(4096);
    let payload = read_one_frame(&mut stream, &mut buf)?;
    dump_frame(dump, "<-", &payload);
    let server = parse_server_hello(&payload)?;
    let mode = server.codec_mode();
    println!("server version : {}", server.server_version);
    println!("connection time: {}", server.connection_time);
    println!("codec mode     : {mode:?}");

    // 3. START_API
    let start = start_api(mode, server.server_version, client_id, "")?;
    dump_frame(dump, "->", &start);
    stream.write_all(&start)?;

    // 4. listen and report
    let deadline = Instant::now() + Duration::from_secs(listen_secs);
    let mut acc: Vec<u8> = Vec::with_capacity(8192);
    let mut chunk = [0u8; 4096];
    while Instant::now() < deadline {
        match stream.read(&mut chunk) {
            Ok(0) => {
                println!("gateway closed the connection");
                break;
            }
            Ok(n) => acc.extend_from_slice(&chunk[..n]),
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock
                || e.kind() == std::io::ErrorKind::TimedOut => continue,
            Err(e) => return Err(e.into()),
        }
        // drain complete frames from the accumulator
        loop {
            match read_frame(&acc)? {
                Some((payload, consumed)) => {
                    dump_frame(dump, "<-", payload);
                    report_envelope(mode, payload);
                    acc.drain(..consumed);
                }
                None => break,
            }
        }
    }
    println!("done.");
    Ok(())
}

fn report_envelope(mode: ibkr_wire::CodecMode, payload: &[u8]) {
    match decode_envelope(mode, payload) {
        Ok(env) => {
            let name = inbound_msg_name(env.msg_id);
            match env.payload {
                Payload::Proto(body) => {
                    println!(
                        "[{:>3} {name}] protobuf, {} bytes (raw id {})",
                        env.msg_id,
                        body.len(),
                        env.raw_msg_id
                    );
                }
                Payload::Fields(_) => {
                    let fields = env.fields().unwrap().remaining_lossy();
                    match env.msg_id {
                        in_::NEXT_VALID_ID => {
                            println!("[  9 NEXT_VALID_ID] next order id: {}", fields.get(1).map(String::as_str).unwrap_or("?"));
                        }
                        in_::MANAGED_ACCTS => {
                            println!("[ 15 MANAGED_ACCTS] accounts: {}", fields.get(1).map(String::as_str).unwrap_or("?"));
                        }
                        in_::ERR_MSG => {
                            println!("[  4 ERR_MSG/INFO] {}", fields.join(" | "));
                        }
                        _ => println!("[{:>3} {name}] fields: {fields:?}", env.msg_id),
                    }
                }
            }
        }
        Err(e) => println!("[decode error] {e}: {}", hex_preview(payload)),
    }
}

fn read_one_frame(stream: &mut TcpStream, acc: &mut Vec<u8>) -> Result<Vec<u8>> {
    let mut chunk = [0u8; 4096];
    loop {
        if let Some((payload, consumed)) = read_frame(acc)? {
            let out = payload.to_vec();
            acc.drain(..consumed);
            return Ok(out);
        }
        let n = stream.read(&mut chunk).context("reading from gateway")?;
        if n == 0 {
            bail!("gateway closed the connection during handshake");
        }
        acc.extend_from_slice(&chunk[..n]);
    }
}

fn dump_frame(enabled: bool, dir: &str, bytes: &[u8]) {
    if !enabled {
        return;
    }
    println!("{dir} {} bytes", bytes.len());
    for line in bytes.chunks(16) {
        let hex: Vec<String> = line.iter().map(|b| format!("{b:02x}")).collect();
        let ascii: String = line
            .iter()
            .map(|&b| if (0x20..0x7f).contains(&b) { b as char } else { '.' })
            .collect();
        println!("   {:<48} {ascii}", hex.join(" "));
    }
}

fn hex_preview(bytes: &[u8]) -> String {
    bytes
        .iter()
        .take(24)
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}
