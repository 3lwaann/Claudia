//! The phone link: a small web server on the home network. Off until the user turns it on.
//! The page is public to the home network; every data call needs the token.

use claudia_core::phone::{self, Api, Route};
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use tiny_http::{Header, Request, Response, Server};

const MAX_IN_FLIGHT: usize = 4;
const MAX_TEXT: usize = 1024 * 1024;

struct Running {
    server: Arc<Server>,
    ip: Ipv4Addr,
}

static RUNNING: Mutex<Option<Running>> = Mutex::new(None);
static TOKEN: Mutex<Option<String>> = Mutex::new(None);
static IN_FLIGHT: AtomicUsize = AtomicUsize::new(0);

// ── Token ────────────────────────────────────────────────────────────────────

fn new_token() -> String {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).expect("the system has no random numbers");
    phone::token_from(&bytes)
}

#[cfg(windows)]
fn stored() -> Option<String> {
    keyring::Entry::new("Claudia", "phone-token").ok()?.get_password().ok().filter(|t| t.len() == 64)
}
#[cfg(not(windows))]
fn stored() -> Option<String> {
    None
}

#[cfg(windows)]
fn store(token: &str) {
    if let Ok(e) = keyring::Entry::new("Claudia", "phone-token") {
        let _ = e.set_password(token);
    }
}
#[cfg(not(windows))]
fn store(_token: &str) {}

fn token() -> String {
    let mut t = TOKEN.lock().unwrap();
    t.get_or_insert_with(|| {
        stored().unwrap_or_else(|| {
            let fresh = new_token();
            store(&fresh);
            fresh
        })
    })
    .clone()
}

// ── Address ──────────────────────────────────────────────────────────────────

/// This PC's address on the home network. Connecting a UDP socket sends nothing.
fn lan_ip() -> Option<Ipv4Addr> {
    // Tests run on this machine only.
    #[cfg(test)]
    return Some(Ipv4Addr::LOCALHOST);
    #[cfg(not(test))]
    lan_ip_real()
}

#[cfg(not(test))]
fn lan_ip_real() -> Option<Ipv4Addr> {
    use std::net::UdpSocket;
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.0.2.1:9").ok()?;
    match s.local_addr().ok()?.ip() {
        IpAddr::V4(v4) => Some(v4),
        IpAddr::V6(_) => None,
    }
}

// ── Server ───────────────────────────────────────────────────────────────────

fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name.as_bytes(), value.as_bytes()).unwrap()
}

fn reply(req: Request, code: u16, content_type: &str, body: impl Into<Vec<u8>>) {
    let r = Response::from_data(body.into())
        .with_status_code(code)
        .with_header(header("Content-Type", content_type))
        .with_header(header("Cache-Control", "no-store"))
        .with_header(header("X-Content-Type-Options", "nosniff"))
        .with_header(header("Referrer-Policy", "no-referrer"))
        .with_header(header(
            "Content-Security-Policy",
            "default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self'; frame-ancestors 'none'",
        ));
    let _ = req.respond(r);
}

fn text(req: Request, code: u16, msg: &str) {
    reply(req, code, "text/plain; charset=utf-8", msg.as_bytes());
}

fn static_file(name: &str) -> (&'static str, &'static [u8]) {
    match name {
        "index.html" => ("text/html; charset=utf-8", include_bytes!("../../phone/index.html")),
        "app.js" => ("text/javascript; charset=utf-8", include_bytes!("../../phone/app.js")),
        "manifest.webmanifest" => ("application/manifest+json", include_bytes!("../../phone/manifest.webmanifest")),
        _ => ("image/svg+xml", include_bytes!("../../phone/icon.svg")),
    }
}

/// The request body, or None when it is bigger than `limit`.
fn body(req: &mut Request, limit: usize) -> Option<Vec<u8>> {
    if req.body_length().is_some_and(|n| n > limit) {
        return None;
    }
    let mut buf = Vec::new();
    req.as_reader().take(limit as u64 + 1).read_to_end(&mut buf).ok()?;
    (buf.len() <= limit).then_some(buf)
}

#[derive(Deserialize)]
struct ChatIn {
    #[serde(default)]
    history: Vec<crate::chat::TurnIn>,
    question: String,
    #[serde(default)]
    model: String,
}

#[derive(Serialize)]
struct ClipOut {
    text: String,
}

fn handle(mut req: Request) {
    // Only devices on the home network.
    if !req.remote_addr().is_some_and(|a| phone::is_private(a.ip())) {
        return text(req, 403, "Home network only.");
    }
    let given = req
        .headers()
        .iter()
        .find(|h| h.field.equiv("x-claudia-token"))
        .map(|h| h.value.as_str().to_string())
        .unwrap_or_default();
    let authed = phone::token_ok(&given, &token());
    let method = req.method().as_str().to_string();
    let url = req.url().to_string();

    match phone::route(&method, &url, authed) {
        Route::Static(name) => {
            let (ct, bytes) = static_file(name);
            reply(req, 200, ct, bytes)
        }
        Route::Unauthorized => text(req, 401, "Pair again."),
        Route::NotFound => text(req, 404, "Not found."),
        Route::Api(Api::Clips) => {
            let list: Vec<ClipOut> = crate::clips::recent().into_iter().map(|c| ClipOut { text: c.text }).collect();
            reply(req, 200, "application/json", serde_json::to_vec(&list).unwrap_or_default())
        }
        Route::Api(Api::SetClip) => match body(&mut req, MAX_TEXT).and_then(|b| String::from_utf8(b).ok()) {
            Some(t) => match crate::clips::put(&t) {
                Ok(()) => text(req, 200, "ok"),
                Err(e) => text(req, 500, &e),
            },
            None => text(req, 413, "That text is too big."),
        },
        Route::Api(Api::Ocr) => match body(&mut req, phone::MAX_BODY) {
            Some(png) => match tauri::async_runtime::block_on(crate::ocr::scan_png(png)) {
                Ok(t) => text(req, 200, &t),
                Err(e) => text(req, 422, &e),
            },
            None => text(req, 413, "That image is too big."),
        },
        Route::Api(Api::Chat) => {
            let parsed = body(&mut req, MAX_TEXT).and_then(|b| serde_json::from_slice::<ChatIn>(&b).ok());
            match parsed {
                Some(c) => match tauri::async_runtime::block_on(crate::chat::claude_ask(c.model, c.history, c.question)) {
                    Ok(t) => text(req, 200, &t),
                    Err(f) => text(req, 502, &f.message),
                },
                None => text(req, 400, "Bad request."),
            }
        }
    }
}

// ── Commands ─────────────────────────────────────────────────────────────────

#[derive(Serialize)]
pub struct Status {
    running: bool,
    /// The address to open on the phone. It holds the pairing token, so show it only on this PC.
    url: Option<String>,
}

fn status() -> Status {
    let r = RUNNING.lock().unwrap();
    Status { running: r.is_some(), url: r.as_ref().map(|r| phone::pairing_url(r.ip, phone::PORT, &token())) }
}

#[tauri::command]
pub fn phone_status() -> Status {
    status()
}

#[tauri::command]
pub fn phone_start() -> Result<Status, String> {
    if RUNNING.lock().unwrap().is_some() {
        return Ok(status());
    }
    let ip = lan_ip().ok_or("Could not find your home network. Are you on wifi?")?;
    if !phone::is_private(IpAddr::V4(ip)) {
        return Err("This PC is not on a home network address, so the phone link stays off.".into());
    }
    let server = Arc::new(Server::http((ip, phone::PORT)).map_err(|e| format!("Could not start the phone link: {e}"))?);
    let worker = server.clone();
    std::thread::spawn(move || {
        for req in worker.incoming_requests() {
            if IN_FLIGHT.fetch_add(1, Ordering::SeqCst) >= MAX_IN_FLIGHT {
                IN_FLIGHT.fetch_sub(1, Ordering::SeqCst);
                text(req, 503, "Busy. Try again.");
                continue;
            }
            std::thread::spawn(move || {
                handle(req);
                IN_FLIGHT.fetch_sub(1, Ordering::SeqCst);
            });
        }
    });
    *RUNNING.lock().unwrap() = Some(Running { server, ip });
    Ok(status())
}

#[tauri::command]
pub fn phone_stop() -> Status {
    if let Some(r) = RUNNING.lock().unwrap().take() {
        r.server.unblock();
    }
    status()
}

/// A new token: phones paired before must scan the code again.
#[tauri::command]
pub fn phone_reset() -> Status {
    let fresh = new_token();
    store(&fresh);
    *TOKEN.lock().unwrap() = Some(fresh);
    status()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get(url: &str, token: Option<&str>) -> (u16, String) {
        let mut r = ureq::get(url);
        if let Some(t) = token {
            r = r.set("x-claudia-token", t);
        }
        match r.call() {
            Ok(resp) => (resp.status(), resp.into_string().unwrap()),
            Err(ureq::Error::Status(c, resp)) => (c, resp.into_string().unwrap_or_default()),
            Err(e) => panic!("{e}"),
        }
    }

    fn post(url: &str, token: Option<&str>, body: &[u8]) -> (u16, String) {
        let mut r = ureq::post(url);
        if let Some(t) = token {
            r = r.set("x-claudia-token", t);
        }
        match r.send_bytes(body) {
            Ok(resp) => (resp.status(), resp.into_string().unwrap()),
            Err(ureq::Error::Status(c, resp)) => (c, resp.into_string().unwrap_or_default()),
            Err(e) => panic!("{e}"),
        }
    }

    #[test]
    fn server_serves_the_page_and_guards_the_data() {
        let st = phone_start().expect("server starts");
        let url = st.url.expect("running server has an address");
        let base = url.split("/?t=").next().unwrap().to_string();
        let tok = url.split("?t=").nth(1).unwrap().to_string();

        // The page is open to the home network.
        let (c, html) = get(&format!("{base}/"), None);
        assert_eq!(c, 200);
        assert!(html.contains("<title>Claudia</title>"));
        assert_eq!(get(&format!("{base}/manifest.webmanifest"), None).0, 200);

        // Data calls: no token and a wrong token are refused.
        assert_eq!(get(&format!("{base}/api/clips"), None).0, 401);
        assert_eq!(get(&format!("{base}/api/clips"), Some("wrong")).0, 401);
        assert_eq!(post(&format!("{base}/api/ocr"), None, b"x").0, 401);
        assert_eq!(post(&format!("{base}/api/chat"), Some("wrong"), b"{}").0, 401);

        // The right token works.
        let (c, body) = get(&format!("{base}/api/clips"), Some(&tok));
        assert_eq!((c, body.as_str()), (200, "[]"));

        // Not a PNG: refused with a clear message, no crash.
        let (c, msg) = post(&format!("{base}/api/ocr"), Some(&tok), b"not an image");
        assert_eq!(c, 422);
        assert!(msg.contains("not a PNG"));

        // Unknown paths and bad chat bodies.
        assert_eq!(get(&format!("{base}/nope"), None).0, 404);
        assert_eq!(post(&format!("{base}/api/chat"), Some(&tok), b"junk").0, 400);

        // Too big a body is refused before it is read.
        let big = vec![0u8; phone::MAX_BODY + 10];
        assert_eq!(post(&format!("{base}/api/ocr"), Some(&tok), &big).0, 413);

        // After a reset, the old token no longer works.
        let new_url = phone_reset().url.unwrap();
        assert_ne!(new_url, url);
        assert_eq!(get(&format!("{base}/api/clips"), Some(&tok)).0, 401);

        // Stopped: the server no longer answers.
        phone_stop();
        assert!(ureq::get(&format!("{base}/")).timeout(std::time::Duration::from_secs(2)).call().is_err());
    }
}
