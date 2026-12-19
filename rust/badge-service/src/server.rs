use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{BufRead, BufReader, Read as _, Write as _};
use std::net::TcpStream;
use std::process::{Command, Stdio};
use std::sync::Arc;

use serde_json::{json, Value};

use crate::canonical::json_line;
use crate::error::{bad_request, forbidden, internal, ApiError};
use crate::store::Store;

const MAX_BODY: usize = 1_048_576;
const MAX_HEADERS: usize = 100;

#[derive(Clone)]
pub struct Server {
    pub store: Arc<Store>,
}

pub struct Request {
    pub method: String,
    pub path: String,
    headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

impl Request {
    pub fn read(stream: &mut TcpStream) -> Result<Self, ApiError> {
        let mut reader = BufReader::new(stream);
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            return Err(bad_request("empty request"));
        }
        if line.len() > 8192 {
            return Err(bad_request("request line is too large"));
        }
        let mut parts = line.split_whitespace();
        let method = parts
            .next()
            .ok_or_else(|| bad_request("missing method"))?
            .to_string();
        let target = parts
            .next()
            .ok_or_else(|| bad_request("missing request target"))?;
        let path = target.split('?').next().unwrap_or(target).to_string();

        let mut headers = HashMap::new();
        let mut header_bytes = 0usize;
        loop {
            let mut header = String::new();
            if reader.read_line(&mut header)? == 0 || header == "\r\n" || header == "\n" {
                break;
            }
            header_bytes = header_bytes.saturating_add(header.len());
            if header.len() > 8192 || header_bytes > 32_768 {
                return Err(bad_request("request headers are too large"));
            }
            let (name, value) = header
                .split_once(':')
                .ok_or_else(|| bad_request("malformed header"))?;
            if headers.len() >= MAX_HEADERS {
                return Err(bad_request("too many headers"));
            }
            let name = name.trim().to_ascii_lowercase();
            if name.is_empty() || name == "transfer-encoding" {
                return Err(bad_request("unsupported or invalid header"));
            }
            if headers.insert(name, value.trim().to_string()).is_some() {
                return Err(bad_request("duplicate header"));
            }
        }

        let length: usize = headers
            .get("content-length")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0);
        if length > MAX_BODY {
            return Err(bad_request("request body is too large"));
        }
        let mut body = vec![0u8; length];
        reader.read_exact(&mut body)?;
        Ok(Request {
            method,
            path,
            headers,
            body,
        })
    }

    fn header(&self, name: &str) -> &str {
        self.headers.get(name).map(String::as_str).unwrap_or("")
    }

    fn body_json(&self) -> Result<Value, ApiError> {
        if self.body.is_empty() {
            Ok(json!({}))
        } else {
            Ok(serde_json::from_slice(&self.body)?)
        }
    }
}

fn curl_config_value(value: &str) -> String {
    let escaped = value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r");
    format!("\"{escaped}\"")
}

fn send_telegram_message(chat_id: Value, text: &str) -> Result<(), ApiError> {
    let token = env::var("GRP_BOT_TOKEN")
        .map_err(|_| internal("GRP_BOT_TOKEN is not configured"))?;
    if token.is_empty() {
        return Err(internal("GRP_BOT_TOKEN is not configured"));
    }
    let body = serde_json::to_string(&json!({"chat_id": chat_id, "text": text}))?;
    let url = format!("https://api.telegram.org/bot{token}/sendMessage");
    let config = format!(
        "url = {}\nheader = {}\ndata-binary = {}\n",
        curl_config_value(&url),
        curl_config_value("Content-Type: application/json"),
        curl_config_value(&body)
    );
    let mut child = Command::new("curl")
        .args(["--fail", "--silent", "--show-error", "--max-time", "15", "--config", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(config.as_bytes())?;
    }
    let output = child.wait_with_output()?;
    if !output.status.success() {
        return Err(internal("Telegram sendMessage request failed"));
    }
    let response: Value = serde_json::from_slice(&output.stdout)?;
    if response.get("ok").and_then(Value::as_bool) != Some(true) {
        return Err(internal("Telegram sendMessage was rejected"));
    }
    Ok(())
}

fn is_private_chat(message: &Value) -> bool {
    message
        .get("chat")
        .and_then(|chat| chat.get("type"))
        .and_then(Value::as_str)
        == Some("private")
}

pub struct Response {
    status: u16,
    content_type: &'static str,
    body: Vec<u8>,
}

impl Response {
    fn json(status: u16, value: &Value) -> Self {
        let body = json_line(value).unwrap_or_else(|_| b"{}".to_vec());
        Response {
            status,
            content_type: "application/json",
            body,
        }
    }

    fn error(error: &ApiError) -> Self {
        let message = if error.status() >= 500 {
            "internal server error".to_string()
        } else {
            error.message()
        };
        Self::json(error.status(), &json!({"error": message}))
    }

    fn bytes(status: u16, body: Vec<u8>) -> Self {
        Response {
            status,
            content_type: "application/octet-stream",
            body,
        }
    }
}

pub fn error_response(error: &ApiError) -> Response {
    Response::error(error)
}

impl Server {
    pub fn handle(&self, request: &Request) -> Response {
        match self.route(request) {
            Ok(response) => response,
            Err(error) => Response::error(&error),
        }
    }

    fn route(&self, request: &Request) -> Result<Response, ApiError> {
        match request.method.as_str() {
            "GET" => self.get(request),
            "POST" => self.post(request),
            _ => Err(ApiError::NotFound),
        }
    }

    fn get(&self, request: &Request) -> Result<Response, ApiError> {
        if request.path == "/healthz" {
            return Ok(Response::json(200, &json!({"ok": true})));
        }
        if let Some(raw_name) = request.path.strip_prefix("/data/") {
            let name = raw_name.rsplit('/').next().unwrap_or("");
            if name.is_empty()
                || name.contains("..")
                || !(name.ends_with(".json") || name.ends_with(".sig"))
            {
                return Err(ApiError::NotFound);
            }
            for folder in ["", "signatures"] {
                let path = if folder.is_empty() {
                    self.store.data_dir().join(name)
                } else {
                    self.store.data_dir().join(folder).join(name)
                };
                if let Ok(bytes) = fs::read(path) {
                    return Ok(Response::bytes(200, bytes));
                }
            }
            return Err(ApiError::NotFound);
        }
        Err(ApiError::NotFound)
    }

    fn post(&self, request: &Request) -> Result<Response, ApiError> {
        match request.path.as_str() {
            "/challenge" => {
                let code = self.store.new_challenge()?;
                Ok(Response::json(
                    200,
                    &json!({"code": code, "expires_in": 300}),
                ))
            }
            "/telegram/webhook" => self.webhook(request),
            "/admin/grant" | "/admin/revoke" => self.admin(request),
            _ => Err(ApiError::NotFound),
        }
    }

    fn webhook(&self, request: &Request) -> Result<Response, ApiError> {
        let expected = env::var("GRP_BOT_SECRET").unwrap_or_default();
        if expected.is_empty() || request.header("x-telegram-bot-api-secret-token") != expected {
            return Err(forbidden("bad secret"));
        }
        let body = request.body_json()?;
        let message = body.get("message").cloned().unwrap_or_else(|| json!({}));
        // A bind token is an administrator credential. Never issue it for
        // group/channel updates, where Telegram would expose it to every member.
        if !is_private_chat(&message) {
            return Ok(Response::json(200, &json!({"ok": true})));
        }
        let text = message
            .get("text")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        let mut parts = text.split_whitespace();
        let command = parts.next().unwrap_or("").split('@').next().unwrap_or("");
        if command != "/bind" {
            return Ok(Response::json(200, &json!({"ok": true})));
        }
        let code = parts.next().unwrap_or("").to_uppercase();
        if code.is_empty() || parts.next().is_some() {
            return Err(bad_request("usage: /bind CODE"));
        }
        let id = message.get("from").and_then(|from| from.get("id"));
        let telegram_id = match id {
            Some(Value::Number(number)) => number.as_u64().map(|value| value.to_string()),
            Some(Value::String(value)) => Some(value.clone()),
            _ => None,
        }
        .ok_or_else(|| forbidden("not an owner"))?;
        let chat_id = message
            .get("chat")
            .and_then(|chat| chat.get("id"))
            .cloned()
            .ok_or_else(|| bad_request("missing Telegram chat id"))?;
        let session = self.store.bind(&code, &telegram_id)?;
        let reply = format!(
            "grapeGram admin session (valid 60 min):\n{}\nDo not share this token.",
            session
        );
        if let Err(error) = send_telegram_message(chat_id, &reply) {
            let _ = self.store.discard_session(&session);
            return Err(error);
        }
        Ok(Response::json(200, &json!({"ok": true})))
    }

    fn admin(&self, request: &Request) -> Result<Response, ApiError> {
        let token = request
            .header("authorization")
            .strip_prefix("Bearer ")
            .unwrap_or("");
        let body = request.body_json()?;
        let user_id = match body.get("user_id") {
            Some(Value::String(value)) => value.clone(),
            Some(Value::Number(value)) => value.to_string(),
            _ => String::new(),
        };
        let badge = body
            .get("badge")
            .and_then(Value::as_str)
            .unwrap_or("grapegram");
        let reason = body.get("reason").and_then(Value::as_str).unwrap_or("");
        let enabled = request.path.ends_with("grant");
        let version = self
            .store
            .mutate(token, &user_id, badge, enabled, reason)?;
        Ok(Response::json(
            200,
            &json!({"ok": true, "version": version}),
        ))
    }
}

pub fn write_response(stream: &mut TcpStream, response: Response) -> std::io::Result<()> {
    let reason = match response.status {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        500 => "Internal Server Error",
        _ => "Unknown",
    };
    let head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        response.status,
        reason,
        response.content_type,
        response.body.len()
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(&response.body)?;
    stream.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curl_config_escapes_tokens_and_json_values() {
        assert_eq!(
            curl_config_value("a\"b\\c\n"),
            "\"a\\\"b\\\\c\\n\""
        );
    }

    #[test]
    fn bind_webhook_accepts_only_private_chats() {
        assert!(is_private_chat(&json!({
            "chat": {"type": "private"}
        })));
        assert!(!is_private_chat(&json!({
            "chat": {"type": "group"}
        })));
        assert!(!is_private_chat(&json!({
            "chat": {"type": "supergroup"}
        })));
        assert!(!is_private_chat(&json!({
            "from": {"id": 7293365262u64}
        })));
    }
}
