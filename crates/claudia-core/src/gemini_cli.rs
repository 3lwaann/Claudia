//! Gemini through Google's Gemini CLI, signed in with the user's own Google account.
//! Claudia reads no login. The flags were checked against Gemini CLI 0.73.

/// Arguments for one headless run. The prompt itself goes on stdin and is
/// appended to `instruction`. Plan mode is Gemini CLI's read-only mode.
pub fn build_args(model: &str, instruction: &str) -> Vec<String> {
    let mut a: Vec<String> = ["--approval-mode", "plan", "-o", "text", "-p", instruction].iter().map(|s| s.to_string()).collect();
    if !model.trim().is_empty() {
        a.push("-m".into());
        a.push(model.trim().into());
    }
    a
}

/// Whether the failure means the user has not signed in yet.
pub fn needs_login(stderr: &str, exit_code: Option<i32>) -> bool {
    let e = stderr.to_lowercase();
    exit_code == Some(41) || ["auth method", "gemini_api_key", "not logged in", "login required"].iter().any(|k| e.contains(k))
}

/// The answer, or why there is none. `exit_code` is None when the process was killed.
pub fn parse_output(stdout: &[u8], exit_code: Option<i32>, stderr: &str) -> Result<String, String> {
    if exit_code.is_none() {
        return Err("Gemini CLI stopped before it answered.".into());
    }
    let out = String::from_utf8_lossy(stdout);
    let out = out.trim();
    if exit_code == Some(0) && !out.is_empty() {
        return Ok(out.to_string());
    }
    // The CLI prints notices (like the folder trust one) before the real error.
    let why = stderr
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("Approval mode overridden"))
        .last();
    Err(why.unwrap_or("Gemini CLI gave no answer.").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has(a: &[String], pair: [&str; 2]) -> bool {
        a.windows(2).any(|w| w[0] == pair[0] && w[1] == pair[1])
    }

    #[test]
    fn args_are_read_only_text_and_headless() {
        let a = build_args("", "Be brief.");
        assert!(has(&a, ["--approval-mode", "plan"]));
        assert!(has(&a, ["-o", "text"]));
        assert!(has(&a, ["-p", "Be brief."]));
        assert!(!a.contains(&"--yolo".to_string()));
        assert!(!a.contains(&"-m".to_string()));
    }

    #[test]
    fn args_include_the_model_when_given() {
        let a = build_args("gemini-2.5-pro", "x");
        assert!(has(&a, ["-m", "gemini-2.5-pro"]));
    }

    #[test]
    fn exit_code_41_and_the_auth_message_mean_not_signed_in() {
        assert!(needs_login("", Some(41)));
        assert!(needs_login("Please set an Auth method in your settings.json", Some(1)));
        assert!(needs_login("error: GEMINI_API_KEY is not set", None));
        assert!(!needs_login("network is down", Some(1)));
    }

    #[test]
    fn parse_returns_trimmed_stdout_on_success() {
        assert_eq!(parse_output(b"  Four.\n", Some(0), "").unwrap(), "Four.");
    }

    #[test]
    fn parse_failure_shows_the_last_stderr_line() {
        let e = parse_output(b"", Some(1), "warn: x\nQuota exceeded.\n").unwrap_err();
        assert_eq!(e, "Quota exceeded.");
    }

    #[test]
    fn parse_empty_success_and_killed_runs_give_a_clear_error() {
        assert_eq!(parse_output(b" \n", Some(0), "").unwrap_err(), "Gemini CLI gave no answer.");
        assert_eq!(parse_output(b"", None, "").unwrap_err(), "Gemini CLI stopped before it answered.");
    }

    #[test]
    fn parse_ignores_the_trust_notice_line() {
        let e = parse_output(
            b"",
            Some(1),
            "Approval mode overridden to \"default\" because the current folder is not trusted.\n",
        )
        .unwrap_err();
        assert_eq!(e, "Gemini CLI gave no answer.");
    }
}
