# Agent Learning Plan: DeepSeek API Foundation (Hands-On Mode)

> **Mode:** Learner writes all code; mentor guides one unit per turn, reviews attempts, and explains concepts & tradeoffs.

## Goal & Architecture

Build the foundational config + HTTP/JSON request layer of a Rust agent:

1. Parse provider and model configuration from `src/models.json` into strongly typed Rust structs.
2. Resolve the `$DEEPSEEK_API_KEY` reference from the environment.
3. Send a typed JSON conversation context (`messages`) to DeepSeek's Chat Completions API and extract the assistant's reply.

### Data Flow

```text
src/models.json
  -> load_models_config() -> ModelsConfig (HashMap<String, ProviderConfig>)
  -> resolve "$DEEPSEEK_API_KEY" from Env
  -> DeepSeekClient
  -> Vec<Message> -> ChatRequest (JSON) -> POST /chat/completions
  -> HTTP status check -> ChatResponse -> Message (assistant reply)
```

### Key Invariants

- **Match the JSON shape from the inside out:** Model the innermost JSON object first (`ModelConfig`), then wrap it (`ProviderConfig`), then the root (`ModelsConfig`).
- **Own strings inside structs (`String`, not `str`):** Structs that hold parsed JSON data must own their text on the heap (`String`), because `str` has no known size at compile time.
- **Map JSON naming to Rust naming:** Keep idiomatic `snake_case` field names in Rust and bridge `"camelCase"` JSON keys with `#[serde(rename_all = "camelCase")]`.
- **Secret hygiene:** `models.json` stores only the env var reference (`"$DEEPSEEK_API_KEY"`), never the raw key; resolve it at runtime and fail fast if missing.
- **Check HTTP status before parsing JSON:** Verify 2xx status before deserializing API responses.

## Concepts & Patterns

- **`serde` + `serde_json` split:** `serde` defines the `Serialize`/`Deserialize` traits and derive macros; `serde_json` implements the JSON format.
- **Nested structs & `HashMap`:** Fixed-key JSON objects map to `struct`s; dynamic-key JSON objects (like `"providers": { "deepseek": ... }`) map to `HashMap<String, T>`.
- **Ownership (`String` vs `&str`) and `Result<T, E>`:** Why deserialized structs own `String`s and why `?` requires a `Result` return type.
- **Making illegal states unrepresentable (`enum`):** Modeling chat roles with a `Role` enum instead of raw `String`s.
- **Explicit error propagation:** Returning `Result` instead of `.unwrap()` so I/O and parse errors report cleanly.

## Ordered Implementation Checklist

Status legend: `[ ]` Pending · `[~]` In review · `[x]` Approved

### Milestone 0: Dependencies for JSON Parsing

- [x] `Cargo.toml` — Add `serde` with `features = ["derive"]` alongside `serde_json`.

### Milestone 1: Parsing `src/models.json` into Structs

- [x] `ModelConfig` struct — One item in `"models"` (`id`, `name`, `reasoning`).
- [x] `ProviderConfig` struct — One provider entry (`baseUrl`, `api`, `apiKey`, `models`) using `camelCase` serde mapping.
- [x] `ModelsConfig` struct — Top-level root object holding `providers: HashMap<String, ProviderConfig>`.
- [x] `load_models_config` function — Opens/reads a JSON file path and deserializes it into `ModelsConfig`, returning `Result`.
- [x] `resolve_api_key` method — Resolves `"$ENV_VAR"` syntax into the actual environment variable value.
- [x] Harden `resolve_api_key` with `secret_string::SecretString<String>` — Remove manual `Debug` impl, reject empty/whitespace keys, and return `Result<SecretString<String>, ...>`.

### Milestone 2: DeepSeek Chat Wire Types

- [x] `Role` enum — Strongly typed message role (`System`, `User`, `Assistant`) serialized as lowercase JSON.
- [x] `Message` struct — A single conversation turn (`role`, `content`).
- [x] `ChatRequest` struct — Outgoing JSON payload (`model`, `messages`).
- [x] `Choice` struct — One candidate completion (`message`, `finish_reason`).
- [x] `ChatResponse` struct — Top-level deserialized API response (`choices`).

### Milestone 3: Provider Trait, HTTP Client & End-to-End Run

- [x] `LlmProvider` trait — Provider-agnostic interface (`chat(&self, messages: &[Message])`) that any API protocol adapter can implement.
- [x] `Cargo.toml` HTTP & async dependencies — Add `reqwest` (`json` feature) and `tokio` (`macros`, `rt-multi-thread`), and remove unused `http`.
- [x] `OpenAiCompatClient` struct — Holds reusable HTTP client and resolved provider config (`base_url`, `api_key`, `model`).
- [x] `impl LlmProvider for OpenAiCompatClient` — Sends JSON `ChatRequest` with Bearer auth, checks HTTP status, returns assistant `Message`.
- [x] `main` — Loads `src/models.json`, builds the client, sends a sample message context via `LlmProvider`, and prints the result.
