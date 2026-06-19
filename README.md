# rust-gemini-chat
 
A terminal-based, multi-turn chat assistant written in Rust, powered by Google's Gemini API. Built as a systems-level alternative to the typical Python/Node wrapper — async I/O, type-safe API contracts, and zero-cost session management.
 
```
━━━ Gemini Chat ━━━
Type 'exit' to quit, 'reset' to clear history.
 
You: explain ownership in rust in 2 lines
Gemini: Ownership means each value has exactly one owner responsible for
its memory. When the owner goes out of scope, Rust automatically frees it.
```
 
## Why Rust for this
 
Most "AI chat CLI" projects are Python or Node scripts with a `requests.post()` call. This one isn't:
 
- **Async from the ground up** — `tokio` drives the event loop, not a blocking script
- **Type-safe API contracts** — Gemini's request/response shape is modeled with `serde` structs, so malformed payloads fail at compile time, not at runtime in production
- **Memory-safe session state** — conversation history is owned and trimmed without garbage collection overhead
- **Small footprint** — a compiled binary with no runtime/interpreter, fast startup, low memory use compared to equivalent Python tooling
## Features
 
- 🔄 Multi-turn conversation with context retention
- ✂️ Automatic history trimming to stay within context limits
- 🔐 API key loaded securely from `.env` (never hardcoded, never logged)
- ⚙️ Configurable system prompt and model via environment variables
- 🖥️ Clean REPL interface with colored output and command history (`rustyline`)
- ♻️ `reset` command to clear session mid-conversation
- 🛡️ Graceful error handling — failed requests don't corrupt session state
## Tech Stack
 
| Component | Crate |
|---|---|
| Async runtime | `tokio` |
| HTTP client | `reqwest` |
| Serialization | `serde`, `serde_json` |
| Env config | `dotenvy` |
| Terminal UX | `rustyline`, `colored` |
| Error handling | `anyhow` |
 
## Architecture
 
```
src/
├── main.rs       # REPL loop, user I/O
├── client.rs     # Gemini API client (HTTP, auth, parsing)
├── models.rs     # Request/response structs (serde-mapped)
├── session.rs    # Conversation history + context trimming
└── config.rs     # Environment-based configuration loading
```
 
## Getting Started
 
### Prerequisites
- Rust 1.78+ (`rustup` recommended)
- A free Gemini API key from [aistudio.google.com](https://aistudio.google.com)
### Setup
 
```bash
git clone https://github.com/Dineshv0311/rust-gemini-chat.git
cd rust-gemini-chat
 
# Add your API key
echo "GEMINI_API_KEY=your_key_here" > .env
echo "GEMINI_MODEL=gemini-1.5-flash" >> .env
echo "SYSTEM_PROMPT=You are a concise, helpful assistant." >> .env
 
cargo build
cargo run
```
 
### Usage
 
```
You: <type your message>
Gemini: <response>
 
Commands:
  reset   — clear conversation history
  exit    — quit the program
```
 
## Roadmap
 
- [ ] Streaming responses via Server-Sent Events (`streamGenerateContent`)
- [ ] Concurrent multi-session support with `tokio::spawn`
- [ ] Local SQLite cache for repeated/similar queries
- [ ] Multi-model routing (general chat vs. code-specific prompts)
- [ ] Optional `axum`-based web frontend
- [ ] Natural-language → ROS 2 command bridge (robotics integration)
## Security Notes
 
- `.env` is git-ignored — API keys are never committed
- No user prompt/response content is logged to disk or stdout beyond the terminal session
- For production deployment, swap `.env` for a secrets manager (AWS Secrets Manager, Vault, or OS keychain via the `keyring` crate)
## License
 
MIT
 
## Author
 
Dinesh — [GitHub](https://github.com/Dineshv0311)
