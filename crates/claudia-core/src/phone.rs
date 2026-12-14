//! Rules for the phone link: who may connect, which request goes where.
//! The phone page is served on the home network only, and every data call needs the token.

use std::net::{IpAddr, Ipv4Addr};

pub const PORT: u16 = 47821;
/// Largest image the phone may send.
pub const MAX_BODY: usize = 15 * 1024 * 1024;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Api {
    Clips,
    SetClip,
    Ocr,
    Chat,
}

#[derive(Debug, PartialEq)]
pub enum Route {
    Static(&'static str),
    Api(Api),
    Unauthorized,
    NotFound,
}

/// The page address to open on the phone.
pub fn pairing_url(ip: Ipv4Addr, port: u16, token: &str) -> String {
    format!("http://{ip}:{port}/?t={token}")
}

/// Compares two tokens without stopping at the first difference.
pub fn token_ok(given: &str, expected: &str) -> bool {
    if expected.is_empty() || given.len() != expected.len() {
        return false;
    }
    given.bytes().zip(expected.bytes()).fold(0u8, |acc, (a, b)| acc | (a ^ b)) == 0
}

/// Home-network addresses only: 10.x, 172.16-31.x, 192.168.x, and this PC itself.
pub fn is_private(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_private() || v4.is_loopback(),
        IpAddr::V6(_) => false,
    }
}

/// A token from 32 random bytes.
pub fn token_from(bytes: &[u8; 32]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Which handler gets a request. `authed` is whether the token was right.
pub fn route(method: &str, path: &str, authed: bool) -> Route {
    let path = path.split('?').next().unwrap_or("");
    if let Some(api) = match (method, path) {
        ("GET", "/api/clips") => Some(Api::Clips),
        ("POST", "/api/clip") => Some(Api::SetClip),
        ("POST", "/api/ocr") => Some(Api::Ocr),
        ("POST", "/api/chat") => Some(Api::Chat),
        _ => None,
    } {
        return if authed { Route::Api(api) } else { Route::Unauthorized };
    }
    // A data call with the wrong method is not found, with or without the token.
    if path.starts_with("/api/") {
        return if authed { Route::NotFound } else { Route::Unauthorized };
    }
    match (method, path) {
        ("GET", "/" | "/index.html") => Route::Static("index.html"),
        ("GET", "/app.js") => Route::Static("app.js"),
        ("GET", "/manifest.webmanifest") => Route::Static("manifest.webmanifest"),
        ("GET", "/icon.svg") => Route::Static("icon.svg"),
        _ => Route::NotFound,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairing_url_has_ip_port_and_token() {
        let u = pairing_url(Ipv4Addr::new(192, 168, 1, 20), 47821, "abc");
        assert_eq!(u, "http://192.168.1.20:47821/?t=abc");
    }

    #[test]
    fn token_ok_matches_only_the_exact_token() {
        assert!(token_ok("abc123", "abc123"));
        assert!(!token_ok("abc124", "abc123"));
        assert!(!token_ok("abc", "abc123"));
        assert!(!token_ok("", "abc123"));
        assert!(!token_ok("anything", ""));
    }

    #[test]
    fn is_private_accepts_home_networks_only() {
        for ip in ["10.0.0.5", "172.16.0.1", "172.31.255.1", "192.168.1.5", "127.0.0.1"] {
            assert!(is_private(ip.parse().unwrap()), "{ip}");
        }
        for ip in ["8.8.8.8", "172.32.0.1", "172.15.0.1", "169.254.1.1", "100.64.0.1", "::1", "2001:db8::1"] {
            assert!(!is_private(ip.parse().unwrap()), "{ip}");
        }
    }

    #[test]
    fn token_from_is_64_hex_characters() {
        let t = token_from(&[0xAB; 32]);
        assert_eq!(t.len(), 64);
        assert!(t.starts_with("abab"));
        assert!(t.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn pages_need_no_token() {
        assert_eq!(route("GET", "/", false), Route::Static("index.html"));
        assert_eq!(route("GET", "/app.js", false), Route::Static("app.js"));
        assert_eq!(route("GET", "/manifest.webmanifest", false), Route::Static("manifest.webmanifest"));
        assert_eq!(route("GET", "/icon.svg", false), Route::Static("icon.svg"));
    }

    #[test]
    fn data_calls_need_the_token() {
        for (m, p) in [("GET", "/api/clips"), ("POST", "/api/clip"), ("POST", "/api/ocr"), ("POST", "/api/chat")] {
            assert_eq!(route(m, p, false), Route::Unauthorized, "{m} {p}");
        }
        assert_eq!(route("GET", "/api/clips", true), Route::Api(Api::Clips));
        assert_eq!(route("POST", "/api/clip", true), Route::Api(Api::SetClip));
        assert_eq!(route("POST", "/api/ocr", true), Route::Api(Api::Ocr));
        assert_eq!(route("POST", "/api/chat", true), Route::Api(Api::Chat));
    }

    #[test]
    fn wrong_method_unknown_paths_and_traversal_are_not_found() {
        assert_eq!(route("GET", "/api/ocr", true), Route::NotFound);
        assert_eq!(route("POST", "/", true), Route::NotFound);
        assert_eq!(route("GET", "/nope", true), Route::NotFound);
        assert_eq!(route("GET", "/../secrets", true), Route::NotFound);
        assert_eq!(route("GET", "/app.js?x=1", false), Route::Static("app.js"));
    }
}
