# Claudia: design

## Why
A small always-there helper for Windows. It grabs text from images, keeps what you copy, helps with code, and runs Claude Code through your own Claude login (no API key). Most of it works offline and costs no tokens. Gemini is an optional extra. Your phone connects to it.

## Goals
- Starts with Windows, lives in the tray, opens from a floating widget and a hotkey.
- Offline tools, zero tokens: OCR, clipboard history, code helpers.
- Run Claude Code and chat with it through the installed `claude` tool (your subscription login, no API).
- Optional Gemini key, stored only on the PC.
- Phone: pair once over home wifi, then use Claudia from the phone.
- Reuse as much of Coucou as the licence allows.

## Non-goals
- No cloud account, no telemetry, no ads.
- No Mac or iPhone build in this project.
- No Mochi character, Coucou icon or Coucou sounds. They are not ours to reuse.

## Anti-goals
- Spending Claude or Gemini tokens without being asked.
- Sending screenshots or clipboard text anywhere unless the user starts it.

## Approaches
- A. Fork Coucou's Windows app (Tauri, Rust and web UI). Real widget, tray, hotkeys, small install. Chosen.
- B. Node server and browser window. Simpler, but cannot float or use hotkeys. Rejected.
- C. Electron. Same features as A, 150 MB or more. Rejected.

## What we take from Coucou (MIT code, Windows folder and phone link)
- Island/widget shell, tray, global hotkeys, start with Windows.
- Claude Code chat and permission approvals (`claude.rs`, `chat.rs`, hooks).
- Clipboard history (`clips.rs`), notes, voice, file drop.
- Phone link: server, pairing, relay crypto (`phone_link/`).
- Gemini through the OpenAI-compatible client (`openai_compat.rs`), if its endpoint supports it.
- We keep the MIT notice and credit Louis Raillé and Rhytam Biswas.

## What we remove or replace
- Name, icon, Mochi, sounds, outfits, wardrobe: replaced by Claudia (new logo, new sounds or none).
- Integrations Claudia does not need (Stripe, Vercel, Cal.com, Spotify, crypto, WhatsApp, n8n, Notion, Resend): off by default or removed.
- Auto-update pointing at Coucou's releases: removed.

## New parts
1. **OCR**: use the Windows built-in OCR (Windows.Media.Ocr). Offline, no extra download. Hotkey to draw a box on screen, text goes to the clipboard. Also paste or drop an image into the widget. Fallback: Tesseract if a language is missing.
2. **Copy from images**: after OCR, one click to copy all text, a line, or code (kept as code with indentation).
3. **Code helpers (offline)**: format JSON, pretty-print, diff, regex test, base64, hash, snippets.
4. **Claude Code**: button to start a session in a folder; chat; approve permissions from the widget. Needs `claude` installed and logged in. Claudia never reads or stores the login.
5. **Gemini (optional)**: key field in Settings. Off until a key is added.
6. **Phone**: a web page served by Claudia on the home network, opened from a QR code and added to the home screen. Same pairing and encryption as Coucou's phone link. Android users can also use a ported Coucou Android app later.

## Constraints
- Claude Code through the CLI uses the user's plan limits. That is "no API", not "no limits". The UI says so.
- Windows may flag an unsigned installer. Coucou's README notes a past false positive. We build locally and say so.
- Phone must be on the same wifi unless the relay from Coucou is used. Default is same wifi only.

## Build order
1. Fork, rename to Claudia, strip assets, new logo, builds and starts with Windows.
2. OCR and image copy.
3. Clipboard and code helpers.
4. Claude Code and Gemini.
5. Phone page and pairing.

## Open items (builder's calls, marked)
- Call: logo is a simple original mark made as SVG. Replace any time.
- Call: Windows OCR first, Tesseract only as fallback.
- Call: phone is a web page first (works on iPhone and Android).
