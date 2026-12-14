# Claudia handoff

Repo: 3lwaann/Claudia, branch `claude/kind-curie-w0jll8`. All work is pushed.

## What it is
A Windows tray helper built with Tauri 2 (Rust back end, TypeScript and Vite front end). Rebuilt lean from the idea of Louis-CFM/coucou. Coucou's code is MIT, but its name, Mochi character, icons and sounds are not licensed for reuse. Do not copy them. Credits are in NOTICE.md.

## Layout
- `crates/claudia-core`: pure logic, testable on Linux (ocr, claude, gemini, gemini_cli, antigravity, clips, phone).
- `src-tauri`: the app. `lib.rs` (tray, shortcuts, autostart), `chat.rs` (runs claude / agy / gemini CLIs, sign-in windows, Gemini key), `ocr.rs` (Windows OCR), `clips.rs` (clipboard history), `phone.rs` (LAN server for the phone page).
- `src`: front end. `panels/` has chat, clips, ocr, code, phone, settings. `phone/` is the phone page.
- `.github/workflows/windows.yml`: builds the Windows installer. Artifact name: `Claudia-Windows`.
- Design and plan: `docs/superpowers/specs/` and `docs/superpowers/plans/`.

## How it works
- No tokens: offline OCR, copy from images, code tools, clipboard history (off by default, memory only).
- Chat runs the user's own logins: `claude -p`, Antigravity `agy`, Gemini CLI, or a Gemini API key kept in the Windows keyring.
- Claudia runs these tools on each message. The user only signs in once, with the "Open sign-in window" button.
- Tools are found by PATH and also in common folders, including `%LOCALAPPDATA%\agy\bin`.
- Phone link: plain HTTP on the LAN, private addresses only, secret token, QR code in the Phone panel.
- Hotkeys: Ctrl+Alt+Space toggles, Ctrl+Alt+O opens Scan text. Autostart is on.

## Checks
- `npm test` (37 pass), `cargo test --workspace` (core 55, app 5), `npm run build`.
- `cargo check -p claudia --target x86_64-pc-windows-gnu` for the Windows code.
- Windows-only code has never run on a real PC. CI builds it, nothing more.

## Known gaps
- The look and feel is plain. The user wants the smooth, notch-style feel of the Coucou app, with animation and a floating overlay. This is the main next job.
- No custom screen-box capture. Use Win+Shift+S, then paste.
- Antigravity has not been tested with a real sign-in.
- Phone link is HTTP with a token, so home wifi only.
- Regex tester cannot stop a runaway pattern. Shortcut errors are not shown. No switch to turn off autostart.
- Google ended personal-login in Gemini CLI. Use Antigravity for a personal Google account.

## Rules learned
- Run Windows installs from cmd, not PowerShell.
- Do not open a PR unless asked. Push only to this branch.
