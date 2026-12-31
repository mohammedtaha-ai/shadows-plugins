//! The built program, asked over its standard input and output as an assistant asks it.
#![cfg(windows)]

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use serde_json::{Value, json};

/// Listing the tools never reaches the thread that owns the screen, so nothing is drawn or
/// asked here.
#[test]
fn a_client_is_offered_look_act_and_wait_only() {
    let mut program = Command::new(env!("CARGO_BIN_EXE_shadows-computer"))
        .arg("serve")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut to = program.stdin.take().unwrap();
    let from = BufReader::new(program.stdout.take().unwrap());
    let (tx, lines) = mpsc::channel();
    std::thread::spawn(move || {
        for line in from.lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    for message in [
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": {"name": "test", "version": "1"}
        }}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
    ] {
        writeln!(to, "{message}").unwrap();
    }
    let listed = loop {
        let Ok(line) = lines.recv_timeout(Duration::from_secs(30)) else {
            let _ = program.kill();
            panic!("the program did not list its tools");
        };
        // Anything else on standard output would break the protocol.
        let v: Value = serde_json::from_str(&line).unwrap_or_else(|e| panic!("{e}: {line}"));
        if v["id"] == 2 {
            break v;
        }
    };
    // It ends by itself when the client goes away.
    drop(to);
    assert!(program.wait().unwrap().success());

    let names: Vec<_> = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["look", "act", "wait"]);
}
