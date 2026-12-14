//! Clean up text from OCR, and check an image before it is read.

pub const MAX_SIDE: u32 = 8000;

/// Tidies raw OCR text.
pub fn clean_text(raw: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    for line in raw.replace("\r\n", "\n").lines() {
        let line = line.trim_end();
        // A word split at the end of a line: "exam-" + "ple" (lowercase both sides).
        if let Some(prev) = lines.last_mut() {
            let split = prev.ends_with('-')
                && prev.chars().rev().nth(1).is_some_and(|c| c.is_lowercase())
                && line.chars().next().is_some_and(|c| c.is_lowercase());
            if split {
                prev.pop();
                prev.push_str(line);
                continue;
            }
        }
        // At most one blank line in a row.
        if line.is_empty() && lines.last().is_some_and(|l| l.is_empty()) {
            continue;
        }
        lines.push(line.to_string());
    }
    while lines.first().is_some_and(|l| l.is_empty()) {
        lines.remove(0);
    }
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    lines.join("\n")
}

/// Refuses images that are empty or too big to read safely.
pub fn check_size(width: u32, height: u32) -> Result<(), String> {
    if width == 0 || height == 0 {
        return Err("The image is empty.".into());
    }
    if width > MAX_SIDE || height > MAX_SIDE {
        return Err(format!("The image is too big. Use one under {MAX_SIDE} pixels on each side."));
    }
    Ok(())
}

/// Width and height from the first bytes of a PNG file.
pub fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    const SIG: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    if bytes.len() < 24 || bytes[..8] != SIG || &bytes[12..16] != b"IHDR" {
        return None;
    }
    let w = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
    let h = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
    Some((w, h))
}

/// Final step of a scan: clean the text, and say so when there is none.
pub fn finish(raw: &str) -> Result<String, String> {
    let text = clean_text(raw);
    if text.is_empty() {
        Err("No text found.".into())
    } else {
        Ok(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A real 3x2 PNG header: signature, IHDR length and name, width, height.
    fn header(w: u32, h: u32) -> Vec<u8> {
        let mut v = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13, b'I', b'H', b'D', b'R'];
        v.extend(w.to_be_bytes());
        v.extend(h.to_be_bytes());
        v
    }

    #[test]
    fn png_size_reads_width_and_height() {
        assert_eq!(png_size(&header(3, 2)), Some((3, 2)));
    }

    #[test]
    fn png_size_rejects_other_data() {
        assert_eq!(png_size(b"GIF89a not a png at all......"), None);
        assert_eq!(png_size(&header(3, 2)[..10]), None);
    }

    #[test]
    fn finish_says_no_text_found_when_blank() {
        assert_eq!(finish(" \n  \n"), Err("No text found.".to_string()));
    }

    #[test]
    fn finish_returns_clean_text() {
        assert_eq!(finish("hi  \n").unwrap(), "hi");
    }

    #[test]
    fn clean_text_joins_hyphenated_lines() {
        assert_eq!(clean_text("exam-\nple text"), "example text");
    }

    #[test]
    fn clean_text_keeps_indentation() {
        assert_eq!(clean_text("if x:\n    y = 1\n"), "if x:\n    y = 1");
    }

    #[test]
    fn clean_text_trims_trailing_spaces_and_collapses_blank_lines() {
        assert_eq!(clean_text("a  \n\n\n\n\nb"), "a\n\nb");
    }

    #[test]
    fn clean_text_keeps_a_real_dash_before_a_capital() {
        // "well-\nKnown" is not a split word: keep the hyphen and the break.
        assert_eq!(clean_text("Mon-\nDay"), "Mon-\nDay");
    }

    #[test]
    fn check_size_accepts_normal_images() {
        assert!(check_size(1920, 1080).is_ok());
        assert!(check_size(8000, 8000).is_ok());
    }

    #[test]
    fn check_size_rejects_8001() {
        assert!(check_size(8001, 100).unwrap_err().contains("too big"));
        assert!(check_size(100, 8001).is_err());
    }

    #[test]
    fn check_size_rejects_zero() {
        assert!(check_size(0, 100).unwrap_err().contains("empty"));
        assert!(check_size(100, 0).is_err());
    }
}
