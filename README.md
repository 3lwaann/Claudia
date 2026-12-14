# Claudia

A small helper that lives in your Windows tray. It reads text from images, keeps your copies, helps with code, and talks to Claude through your own login. No API key needed.

Most of it works offline and costs no tokens.

## What it does

| Tool | Works offline | Uses tokens |
|---|---|---|
| Scan text: read text from a screenshot or photo, copy it all, as code, or one line | Yes (Windows built-in text reader) | No |
| Clipboard: your last 30 copies, in memory only, off until you turn it on | Yes | No |
| Code tools: format JSON, compare text, test a regex, Base64, SHA-256, snippets | Yes | No |
| Chat with Claude Code, using your own Claude login | No | Uses your Claude plan limits |
| Chat with Gemini using your Google login (Antigravity CLI) | No | Uses your Google account limits |
| Chat with Gemini using an API key, only if you add one | No | Uses your Gemini key |
| Phone: use Claudia from your phone on your home wifi | Yes | Chat uses your Claude plan |

## Keys

- `Ctrl+Alt+Space`: show or hide Claudia.
- `Ctrl+Alt+O`: open Scan text.
- `Esc`: hide.

To scan something on your screen, press `Win+Shift+S`, snip it, then press `Ctrl+V` in Scan text.

## Claude without an API

Claudia runs the `claude` tool you already have. The **Settings** panel shows if it was found. It never reads your login.

1. Install Node.js, then run: `npm install -g @anthropic-ai/claude-code`
2. Run `claude` in a terminal and sign in once.
3. Open Claudia and send a message.

Chat can only answer. It cannot read or change your files. To work in a project, type the folder in the Chat panel and press **Open Claude Code here**. That opens the real Claude Code in a terminal.

This uses your Claude plan limits. It is "no API key", not "no limits".

## Gemini (optional)

Three ways. Use any of them.

**Antigravity, with your Google login (no key).** Google ended personal Google sign-in for the old Gemini CLI and points people to Antigravity.
1. Install the Antigravity CLI from antigravity.google/docs/cli.
2. Run `agy` in a terminal and sign in with your Google account.
3. Open Claudia. **Antigravity (your Google login)** appears in the Chat list.

This part is built from how a similar app calls it and is tested with a stand-in tool. It has not been tried with a real Google sign-in.

**A Gemini API key.** Get one at aistudio.google.com/apikey and paste it in **Settings** (or in Chat, under **Gemini API key**). It is stored in Windows Credential Manager. **Gemini (API key)** shows in the list only while a key is saved.

**Gemini CLI.** It works with a work or school Google account or an API key, not a personal Google account. Install: `npm install -g @google/gemini-cli`.

Chat through Antigravity and Gemini CLI runs in read-only mode in an empty folder, so it only answers.

## Phone

1. Open the Phone panel and turn on the phone link.
2. Scan the code with your phone camera. Your phone must be on the same wifi.
3. Add the page to your home screen.

The link is off by default. It only answers devices on your home network. Every data call needs a secret token. It uses plain http, so do not use it on public wifi. **Reset pairing** makes old phones scan again.

## Build it

You need Windows 10 or 11, Node.js 22, and Rust.

```bash
npm install
npm test
cargo test --workspace
npm run tauri -- build
```

The installers are in `target/release/bundle`. A GitHub workflow builds them too (`.github/workflows/windows.yml`).

The installer is not code-signed. Windows may show a "Windows protected your PC" screen. Click **More info**, then **Run anyway**.

## Status

Built and tested on Linux. The pure logic has unit tests. The phone server has a real HTTP test. The Windows parts (text reader, clipboard watcher, key storage, terminal launch, tray, start with Windows) compile for Windows but have not been run on a real Windows PC yet. Expect small bugs there.

## Credits

Ideas and some logic come from [Coucou](https://github.com/Louis-CFM/coucou) (MIT). See `NOTICE.md`. Claudia does not use Coucou's name, character, icons or sounds.

MIT licence. See `LICENSE`.

## Phone link notes

- Use it on your home wifi only. The link is plain HTTP with a secret token, so anyone on the same network who sees the link could use it. Turn it off on public wifi.
- If your phone cannot connect, Windows Firewall may be blocking it. Allow Claudia on private networks when Windows asks.
- Use "Reset link" if you think the link leaked.
