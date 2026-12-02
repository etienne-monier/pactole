//! End-to-end tests for TOML documents sent to the server.
//!
//! Editors such as Zed attach the server to every TOML file so that
//! `pactole.toml` gets payee and account completion. The server must serve
//! that file, and leave any other TOML file alone.

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::json;

/// Path to the binary built by cargo for this test run.
const BIN: &str = env!("CARGO_BIN_EXE_pactole-lsp");

const MAIN_PATH: &str = "/journal/main.pactole";
const MAIN_URI: &str = "file:///journal/main.pactole";
const CONFIG_URI: &str = "file:///journal/pactole.toml";
const OTHER_URI: &str = "file:///journal/Cargo.toml";

const MAIN: &str = "2026-01-01 open Actifs:Compte\n\
                    2026-01-01 open Depenses:Divers\n\
                    2026-01-01 commodity EUR\n\
                    payee \"Café de la Gare\"\n";

struct Session {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: u64,
}

impl Session {
    fn start() -> Self {
        let mut child = Command::new(BIN)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn pactole-lsp");
        let stdin = child.stdin.take().expect("piped stdin");
        let stdout = BufReader::new(child.stdout.take().expect("piped stdout"));
        let mut session = Self {
            child,
            stdin,
            stdout,
            next_id: 1,
        };
        let response = session.request(
            "initialize",
            json!({
                "capabilities": {},
                "initializationOptions": { "journal_file": MAIN_PATH },
            }),
        );
        assert!(
            response["result"]["capabilities"].is_object(),
            "initialize failed: {response}"
        );
        session.send(json!({ "jsonrpc": "2.0", "method": "initialized", "params": {} }));
        session
    }

    fn send(&mut self, message: serde_json::Value) {
        let body = message.to_string();
        write!(self.stdin, "Content-Length: {}\r\n\r\n{body}", body.len())
            .expect("write to pactole-lsp");
        self.stdin.flush().expect("flush pactole-lsp");
    }

    fn request(&mut self, method: &str, params: serde_json::Value) -> serde_json::Value {
        let id = self.next_id;
        self.next_id += 1;
        self.send(json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        loop {
            let message = read_message(&mut self.stdout);
            if message["id"] == json!(id) {
                return message;
            }
        }
    }

    fn open(&mut self, uri: &str, language: &str, text: &str) {
        self.send(json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didOpen",
            "params": {
                "textDocument": {
                    "uri": uri,
                    "languageId": language,
                    "version": 1,
                    "text": text,
                },
            },
        }));
    }

    fn complete(&mut self, uri: &str, line: u32, character: u32) -> Vec<String> {
        let response = self.request(
            "textDocument/completion",
            json!({
                "textDocument": { "uri": uri },
                "position": { "line": line, "character": character },
            }),
        );
        response["result"]["items"]
            .as_array()
            .unwrap_or_else(|| panic!("no completion list: {response}"))
            .iter()
            .filter_map(|item| item["label"].as_str().map(str::to_owned))
            .collect()
    }

    fn shutdown(mut self) {
        self.request("shutdown", json!(null));
        self.send(json!({ "jsonrpc": "2.0", "method": "exit" }));
        drop(self.stdin);
        let status = self.child.wait().expect("wait for pactole-lsp");
        assert!(status.success(), "pactole-lsp exited with {status}");
    }
}

fn read_message(reader: &mut impl BufRead) -> serde_json::Value {
    let mut content_length = 0usize;
    loop {
        let mut header = String::new();
        let read = reader.read_line(&mut header).expect("read header");
        assert!(read > 0, "the server closed stdout before answering");
        if header == "\r\n" {
            break;
        }
        if let Some(value) = header.to_ascii_lowercase().strip_prefix("content-length:") {
            content_length = value.trim().parse().expect("a numeric Content-Length");
        }
    }
    let mut body = vec![0u8; content_length];
    reader.read_exact(&mut body).expect("read body");
    serde_json::from_slice(&body).expect("the body is valid JSON")
}

#[test]
fn pactole_toml_completes_payees_from_the_journal() {
    let mut session = Session::start();
    session.open(MAIN_URI, "pactole", MAIN);
    session.open(CONFIG_URI, "toml", "[[import.rules]]\npayee = \"");

    let labels = session.complete(CONFIG_URI, 1, 10);

    assert_eq!(labels, ["Café de la Gare"]);
    session.shutdown();
}

#[test]
fn pactole_toml_completes_accounts_in_a_multi_line_array() {
    let mut session = Session::start();
    session.open(MAIN_URI, "pactole", MAIN);
    session.open(CONFIG_URI, "toml", "[reports]\nuncategorized = [\n  \"Dep");

    let labels = session.complete(CONFIG_URI, 2, 6);

    assert_eq!(labels, ["Depenses:Divers"]);
    session.shutdown();
}

#[test]
fn pactole_toml_is_never_formatted_or_analyzed_as_a_journal() {
    let mut session = Session::start();
    session.open(MAIN_URI, "pactole", MAIN);
    session.open(
        CONFIG_URI,
        "toml",
        "[import]\nbank_account = \"Actifs:Compte\"\n",
    );

    for method in [
        "textDocument/formatting",
        "textDocument/hover",
        "textDocument/codeAction",
    ] {
        let params = match method {
            "textDocument/formatting" => json!({
                "textDocument": { "uri": CONFIG_URI },
                "options": { "tabSize": 2, "insertSpaces": true },
            }),
            "textDocument/codeAction" => json!({
                "textDocument": { "uri": CONFIG_URI },
                "range": {
                    "start": { "line": 0, "character": 0 },
                    "end": { "line": 0, "character": 0 },
                },
                "context": { "diagnostics": [] },
            }),
            _ => json!({
                "textDocument": { "uri": CONFIG_URI },
                "position": { "line": 0, "character": 0 },
            }),
        };
        let response = session.request(method, params);
        assert_eq!(response["result"], json!(null), "{method}: {response}");
        assert!(response["error"].is_null(), "{method}: {response}");
    }
    session.shutdown();
}

#[test]
fn other_toml_files_are_ignored() {
    let mut session = Session::start();
    session.open(MAIN_URI, "pactole", MAIN);
    session.open(OTHER_URI, "toml", "[package]\npayee = \"");

    assert!(session.complete(OTHER_URI, 1, 10).is_empty());
    let response = session.request(
        "textDocument/formatting",
        json!({
            "textDocument": { "uri": OTHER_URI },
            "options": { "tabSize": 2, "insertSpaces": true },
        }),
    );
    assert_eq!(response["result"], json!(null), "{response}");
    session.shutdown();
}
