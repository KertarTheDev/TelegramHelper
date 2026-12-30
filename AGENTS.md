# Helper contributor instructions

Helper is a private Telegram assistant for one authenticated owner. Follow the [product specification](docs/product.md) and [integration notes](docs/integration.md). Keep owner-confirmed decisions and pending choices explicit.

## Product rules

- Authorize both numeric Telegram IDs and require a private chat before processing messages, callbacks or media. Treat all incoming and model text as untrusted.
- Accept requests and media from the owner in the bot DM. Schedule a clear, unambiguous future reminder immediately. Ask for missing or ambiguous details and send a receipt with the resolved time and a Cancel button. Delete a forwarded audio copy only after Telegram confirms transcript delivery. Choose voice output from the current request’s intent, such as pronunciation or an explicit request for audio. Voice input alone does not select audio output.
- Route private responses to the topic of the authorized request. Scope private history by owner chat and topic, with a configurable bounded window. Keep private history out of web-enabled requests. A tool-free call may derive a sanitized standalone search query from the current request and its topic history.
- Keep keys, raw request bodies, private media, and message text out of logs. Use redacted search input and bounded data retention.

## Runtime and state

- Target Rust 2024 on Debian with Docker Compose, SQLite, and typed HTTP requests to the hosted Telegram and OpenAI APIs. Embed pinned RustE local-agent-core for research using Helper-owned tools, journals, budgets, and delivery. Use OpenAI hosted web search as the sole research provider. Use one active poller per token. Keep model names and limits configurable and follow current vendor documentation when selecting or pinning dependencies.
- Commit accepted work before advancing the Telegram polling offset. Keep durable deduplication, and outbound status. Treat ambiguous delivery as requiring reconciliation. Make retries bounded and test restart recovery.
- Enforce research quotas, bounded retries, and an application-side budget before paid calls. Recheck the owner destination immediately before dispatch.

## Verification

- When you discover a bug, trace it to the invariant that failed and check every path that shares it. Prevent the same class of failure with a shared rule, type, validation, or constraint that makes the invalid state hard to represent. Add regression coverage through the normal entry point for the original bug and the related paths. Run those checks before publishing.
- Use synthetic Telegram updates and mocked APIs for routine tests. Cover owner authorization before media downloads, prompt-injection resistance, citations, topic routing, reminder scheduling and restart, transcript delivery before deletion, research evidence validation, replay, edits, timeouts, and quota exhaustion.
- Use a disposable bot for integration checks. Obtain explicit owner authorization before sending to production chats or changing bot permissions.
- Use the installation and service commands in the [operator setup guide](docs/setup.md). Run cargo fmt, cargo clippy, and cargo test before shipping.
