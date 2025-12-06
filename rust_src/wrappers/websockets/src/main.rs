//! SecScoreDB WebSocket Server
//!
//! This is a WebSocket server wrapper for SecScoreDB.

mod errors;
mod handlers;
mod json_utils;
mod protocol;

use protocol::RequestContext;
use secscoredb::SecScoreDB;

use std::env;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use futures_util::{SinkExt, StreamExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Mutex;
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::Message;

/// Print usage information
fn print_usage(program_name: &str) {
    eprintln!(
        "Usage: {} [--port <number>] [--db <path>]",
        program_name
    );
    eprintln!("Options:");
    eprintln!("  --port <number>  WebSocket server port (default: 8765)");
    eprintln!("  --db <path>      Database directory path (default: ./data)");
}

/// Handle a WebSocket connection
async fn handle_connection(
    raw_stream: TcpStream,
    addr: SocketAddr,
    db: Arc<Mutex<SecScoreDB>>,
) {
    println!("[INFO] New connection from: {}", addr);

    let ws_stream = match accept_async(raw_stream).await {
        Ok(ws) => ws,
        Err(e) => {
            eprintln!("[ERROR] WebSocket handshake failed: {}", e);
            return;
        }
    };

    let (mut write, mut read) = ws_stream.split();

    // Connection-specific login state
    let mut current_user_id: Option<i32> = None;

    while let Some(msg) = read.next().await {
        match msg {
            Ok(Message::Text(text)) => {
                println!("[DEBUG] Received: {}", text);

                let response = {
                    let mut db_guard = db.lock().await;
                    let mut ctx = RequestContext {
                        db: &mut *db_guard,
                        current_user_id,
                    };

                    let response_str = protocol::process_message(&text, &mut ctx);
                    
                    // Update login state
                    current_user_id = ctx.current_user_id;
                    
                    response_str
                };

                println!("[DEBUG] Sending: {}", response);
                
                if let Err(e) = write.send(Message::Text(response)).await {
                    eprintln!("[ERROR] Failed to send response: {}", e);
                    break;
                }
            }
            Ok(Message::Close(_)) => {
                println!("[INFO] Connection closed: {}", addr);
                break;
            }
            Ok(Message::Ping(data)) => {
                if let Err(e) = write.send(Message::Pong(data)).await {
                    eprintln!("[ERROR] Failed to send pong: {}", e);
                    break;
                }
            }
            Err(e) => {
                eprintln!("[ERROR] WebSocket error: {}", e);
                break;
            }
            _ => {}
        }
    }

    println!("[INFO] Connection closed: {}", addr);
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let mut port: u16 = 8765;
    let mut db_path = PathBuf::from("./data");

    // Parse command line arguments
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--port" => {
                if i + 1 < args.len() {
                    port = args[i + 1].parse()?;
                    i += 2;
                } else {
                    print_usage(&args[0]);
                    return Ok(());
                }
            }
            "--db" => {
                if i + 1 < args.len() {
                    db_path = PathBuf::from(&args[i + 1]);
                    i += 2;
                } else {
                    print_usage(&args[0]);
                    return Ok(());
                }
            }
            "--help" | "-h" => {
                print_usage(&args[0]);
                return Ok(());
            }
            _ => {
                eprintln!("Unknown argument: {}", args[i]);
                print_usage(&args[0]);
                return Ok(());
            }
        }
    }

    // Initialize database
    let db = match SecScoreDB::new(&db_path) {
        Ok(db) => Arc::new(Mutex::new(db)),
        Err(e) => {
            eprintln!("Failed to initialize database: {}", e);
            return Err(e.into());
        }
    };

    // Create TCP listener
    let addr = format!("0.0.0.0:{}", port);
    let listener = TcpListener::bind(&addr).await?;

    println!(
        "SecScoreDB WebSocket server listening on ws://{}",
        addr
    );
    println!("Database directory: {}", db_path.display());

    // Accept connections
    while let Ok((stream, addr)) = listener.accept().await {
        let db_clone = db.clone();
        tokio::spawn(async move {
            handle_connection(stream, addr, db_clone).await;
        });
    }

    Ok(())
}
