# Example: Building a Rust DeepSeek Agent Client from Scratch

This folder contains a **complete, real end-to-end session** built using [`carbon-based-model-distillation`](../../carbon-based-model-distillation/SKILL.md).

A learner started from an empty `cargo new my_agent` project and wrote **every single struct, trait, module, and async HTTP call themselves**—going from parsing a JSON config file to receiving a live response from the DeepSeek Chat Completions API—while the AI acted strictly as a senior-engineer mentor (maintaining [`PLAN.md`](./PLAN.md), teaching one unit per turn, and reviewing without coding for the user).

## Files in This Example

| File | What the learner built |
| --- | --- |
| [`PLAN.md`](./PLAN.md) | The living blueprint & milestone checklist (all items `[x]`) |
| [`Cargo.toml`](./Cargo.toml) | Dependencies (`serde`, `serde_json`, `secret-string`, `reqwest`, `tokio`) |
| [`src/models.json`](./src/models.json) | Provider/model configuration referencing `"$DEEPSEEK_API_KEY"` |
| [`src/config.rs`](./src/config.rs) | Extracted config module (`ModelConfig`, `ProviderConfig`, `ModelsConfig`, `load_models_config`, `resolve_api_key` with `SecretString<String>`) |
| [`src/main.rs`](./src/main.rs) | Wire types (`Role`, `Message`, `ChatRequest`, `Choice`, `ChatResponse`), `trait LlmProvider`, `OpenAiCompatClient`, and `#[tokio::main] async fn main()` |

---

## Highlights from the Distillation Loop

### Milestone 0 & 1 — Config Parsing, Secret Hygiene & Module Encapsulation
1. **`serde` vs `serde_json` (`Cargo.toml`):** Learned why `serde` with `features = ["derive"]` is separate from the JSON format crate `serde_json`.
2. **`String` vs `str` (`ModelConfig`):** Fixed an initial `base_url: str` sketch after unpacking why unsized `str` cannot live directly in an owned struct.
3. **Catching a real deserialization bug (`ProviderConfig`):** On the first attempt, the learner wrote `models: ModelConfig` (single object) instead of `Vec<ModelConfig>` (JSON array), plus a `ProvierConfig` typo. The mentor explained the exact runtime failure (`invalid type: sequence, expected struct ModelConfig`) without editing the file; the learner fixed both lines themselves.
4. **Why `HashMap<String, ProviderConfig>` (`ModelsConfig`):** Compared fixed-field structs vs `HashMap<String, V>` vs `Vec<T>` for dynamic provider keys (`"deepseek"`, `"openai"`, ...).
5. **Return-type inference & `?` (`load_models_config`):** Unpacked why `serde_json::from_str(&content)` needs `&content` (deref coercion `&String` → `&str`), how `?` converts `serde_json::Error` into `Box<dyn Error>`, why `Ok(...)` re-wraps the result, and how `from_str` knows `T = ModelsConfig` purely at compile time.
6. **Catching a subtle runtime bug & self-correction (`resolve_api_key`):**
   - First attempt used `if self.api_key.strip_prefix('$').is_some()` and passed `&self.api_key` (still containing `$`) into `std::env::var`. Mentor explained why `if let Some(var_name)` is needed to capture the stripped slice.
   - When adding `secret_string::SecretString<String>` and empty-key validation, the learner initially wrote `SecretString::new(var_name)` inside the `else` branch—then caught their own bug seconds later (*"oh I know, only when `var_name` is `None` can we go into `else`"*).
7. **Splitting into `src/config.rs`:** Separated config loading into its own module and intentionally kept `ProviderConfig.api_key` **private**, forcing all callers to use `resolve_api_key()`.

### Milestone 2 — Strongly Typed Wire Schema
8. **`Role`, `Message`, `ChatRequest`, `Choice`, `ChatResponse`:**
   - Used `#[serde(rename_all = "lowercase")]` on `enum Role` (`System`, `User`, `Assistant`) to make invalid role strings impossible at compile time.
   - Used asymmetric derives (`Serialize`-only on `ChatRequest`, `Deserialize`-only on `Choice` / `ChatResponse`).
   - Caught a sneaky bug on `Choice`: `finished_reason: Option<String>` instead of `finish_reason` would have silently deserialized to `None` on every response without throwing an error!

### Milestone 3 — `trait LlmProvider`, Async HTTP & Live Run
9. **Multi-provider architecture from day one:** Asked how to handle multiple APIs → modeled `trait LlmProvider` (`async fn chat(&self, messages: &[Message]) -> Result<Message, Box<dyn Error>>`) and grouped adapters by wire protocol (`"openai-completions"` → `OpenAiCompatClient`).
10. **Async & lifetimes (`'a`, `tokio` vs `pollster`):** Unpacked what `<'a>` labels in borrowed structs and async trait futures, and why `reqwest` requires `tokio`'s I/O reactor (whereas `pollster` panics with *"there is no reactor running"*).
11. **Production HTTP hygiene (`OpenAiCompatClient::chat`):**
    - Learned `format!` only allows plain variable names inline (not `self.base_url`).
    - Checked `!response.status().is_success()` and read `status()` *before* consuming `response` with `text().await`.
    - Replaced `data.choices.first().unwrap().message.clone()` with zero-panic, zero-clone `let Some(first) = data.choices.into_iter().next() else { ... };`.
12. **Hidden early return in `?` (`main`):** Understood why `let cfg = load_models_config(...)?;` requires `async fn main() -> Result<(), Box<dyn Error>>` even though it looks like a plain variable assignment.

---

## Live Run Result (`cargo run`)

With `DEEPSEEK_API_KEY` set in the environment and a two-message JSON context (`Role::System` + `Role::User`), running `cargo run` produced a live response from DeepSeek:

```text
Running `target\debug\my_agent.exe`
Yes. Let’s treat this as a short course. I’ll start with the conceptual core, then give you the mathematical skeleton and a learning roadmap.

## The one-sentence version

**General relativity says gravity is not a force acting in a fixed space; it is the curvature of a dynamical four-dimensional spacetime, and freely falling objects follow the straightest possible paths in that curved spacetime.**
...
```
