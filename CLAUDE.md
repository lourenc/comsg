# comsg

AI-powered commit message generator CLI.

## Tech Stack
- Rust (edition 2024)
- clap 4.5 (derive, env features) — CLI parsing
- ureq 3.x (json feature) — blocking HTTP client
- serde + serde_json — serialization

## Architecture
- `src/main.rs` — CLI args (clap derive), orchestration, output
- `src/diff.rs` — stdin detection + `git diff --staged` execution
- `src/prompt.rs` — system/user prompt construction
- `src/api.rs` — OpenAI and Anthropic API clients (inline modules)

## Conventions
- All errors print to stderr with `error:` prefix and exit(1)
- No async — blocking I/O only
- No colored output — plain text for pipe compatibility
- API keys via env vars: OPENAI_API_KEY, ANTHROPIC_API_KEY

## Build & Test
- `cargo build` / `cargo build --release`
- `cargo run -- -p openai -n 3` (requires API key in env)
- `echo "diff content" | cargo run`
