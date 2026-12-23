# Distillation Transcript: Building a Rust DeepSeek Agent Client

> **Cold-start benchmark:** **2 hours**, **zero prior Rust pretraining** (literally never learned Rust before).  
> Starting from an empty `cargo new` repo, a silicon teacher distilled Rust's ownership, `serde`, traits, and `tokio` async straight into a carbon-based model's biological weights—one atomic unit at a time, without ever overflowing the human context window.
>
> Below is the real, compacted conversation transcript showing [`carbon-based-model-distillation`](../../carbon-based-model-distillation/SKILL.md) in action and how the learning actually happened turn by turn. Every line of Rust was written by the learner; the AI acted strictly as a senior-engineer mentor—assigning one unit per turn, answering *"why?"* questions, and reviewing real files without touching the code.

---

## Setting the Ground Rules

**Learner:**  
> I want to learn to write an agent. Start with a simple URL request using the DeepSeek API key in the env, send a JSON context, and get the result.  
> From now on you don't code — you teach me how to, starting with `src/models.json` and how to parse that from JSON to struct.

Target config file (`src/models.json`):
```json
{
  "providers": {
    "deepseek": {
      "baseUrl": "https://api.deepseek.com",
      "api": "openai-completions",
      "apiKey": "$DEEPSEEK_API_KEY",
      "models": [
        { "id": "deepseek-v4-pro", "name": "DeepSeek V4 Pro", "reasoning": true },
        { "id": "deepseek-v4-flash", "name": "DeepSeek V4 Flash", "reasoning": true }
      ]
    }
  }
}
```

**Mentor:**  
Mapped the blueprint into `PLAN.md` from the **inside out**:
1. `Cargo.toml` (`serde` with `derive` + `serde_json`)
2. `ModelConfig` → `ProviderConfig` → `ModelsConfig` → `load_models_config` → `resolve_api_key`
3. DeepSeek chat wire types (`Role`, `Message`, `ChatRequest`, `Choice`, `ChatResponse`)
4. `trait LlmProvider` → `OpenAiCompatClient` → `#[tokio::main] async fn main()`

---

## Milestone 0 & 1: Parsing `src/models.json` & Secret Hygiene

### Step 1 — `Cargo.toml` (`serde` vs `serde_json`)
**Mentor:** Explained that `serde_json` only implements the JSON format, while `serde = { version = "1", features = ["derive"] }` provides `#[derive(Deserialize)]`.  
**Learner:** Added `serde = { version = "1.0.230", features = ["derive"] }` and replied `check`.  
**Mentor:** Verified `Cargo.toml` → marked `[x]`.

---

### Step 2 — `ModelConfig` (`String` vs `str`)
**Mentor:** Pointed out `base_url: str` in the learner's initial sketch — `str` is unsized, so owned text in a struct must be `String`. Assigned `ModelConfig` (`id`, `name`, `reasoning`).  
**Learner:** Wrote:
```rust
#[derive(Debug, Deserialize)]
struct ModelConfig {
    id: String,
    name: String,
    reasoning: bool,
}
```
**Mentor:** Approved → marked `[x]`.

---

### Step 3 — `ProviderConfig` (Catching a Real Deserialization Bug)
**Mentor:** Introduced `#[serde(rename_all = "camelCase")]` (bridging `"baseUrl"`/`"apiKey"` to Rust `snake_case`) and `Vec<ModelConfig>` for JSON arrays.  
**Learner's first attempt (`check`):**
```rust
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProvierConfig {
    base_url: String,
    api: String,
    api_key: String,
    models: ModelConfig,
}
```
**Mentor (review without editing):**
- Reinforced what's right (`#[derive(Debug, Deserialize)]`, `#[serde(rename_all = "camelCase")]`, the three `String` fields).
- Caught two issues: `models: ModelConfig` expects a single `{ ... }` object instead of the JSON `[...]` array (would fail at runtime with `invalid type: sequence, expected struct ModelConfig` → needs `Vec<ModelConfig>`), and the typo `ProvierConfig` → `ProviderConfig`.

**Learner:** Fixed both lines themselves and replied `check` → marked `[x]`.

---

### Step 4 — `ModelsConfig` (Why `HashMap`?)
**Learner:**
> `why hashmap`

**Mentor:**
- Inside a model (`id`, `name`, `reasoning`), keys are **fixed schema fields** with mixed value types → `struct`.
- Inside `"providers"` (`{ "deepseek": { ... }, "openai": { ... } }`), keys are **dynamic user data** and every value has the same type (`ProviderConfig`) → `HashMap<String, ProviderConfig>`.
- *Tradeoff:* A hardcoded `deepseek: ProviderConfig` field gives compile-time presence checks, but ignores any new provider added to `models.json` until you recompile.

**Learner:** Wrote `ModelsConfig { providers: HashMap<String, ProviderConfig> }` and replied `check` → marked `[x]`.

---

### Step 5 — `load_models_config` (`&str`, `Result`/`?`, `Ok(...)`, and Type Inference)
**Learner's attempt:**
```rust
fn load_models_config(path: &Path) -> Result<ModelsConfig, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(path)?;
    serde_json::from_str(content)
}
```
> `hint the type is not matched`

**Mentor:** Two classic Rust rules on one line:
1. `from_str` borrows `&str`, not owned `String` → pass `&content` (deref coercion `&String` → `&str`).
2. `from_str(&content)` returns `Result<ModelsConfig, serde_json::Error>`, not `Result<ModelsConfig, Box<dyn Error>>` → add `?` to convert the error and wrap in `Ok(...)`.

**Learner:**
> `hint what does ok do here`

**Mentor:** Traced the type at each step:
```text
serde_json::from_str(&content)   ->  Result<ModelsConfig, serde_json::Error>
serde_json::from_str(&content)?  ->  ModelsConfig   (or early-returns Err(Box<dyn Error>))
Ok(...)                          ->  Result<ModelsConfig, Box<dyn Error>>   <- matches return type!
```

**Learner:**
> `How does serde json know of ModelsConfig the one I defined myself?`

**Mentor:** Explained the two compile-time mechanisms (zero runtime reflection):
1. **Return-type inference:** `from_str<'a, T>(s: &'a str) -> Result<T, Error>` infers `T = ModelsConfig` backwards from `load_models_config`'s return type.
2. **`#[derive(Deserialize)]`:** Generated `impl Deserialize for ModelsConfig` at compile time; `serde_json` only tokenizes JSON and feeds tokens into `ModelsConfig::deserialize(...)`.

**Learner:** Updated line 28 to `Ok(serde_json::from_str(&content)?)` and replied `check` → marked `[x]`.

---

### Step 6 — `resolve_api_key` & Hardening with `SecretString`
**Learner's first attempt (`check`):**
```rust
impl ProviderConfig {
    fn resolve_api_key(&self) -> Result<String, Box<dyn std::error::Error>> {
        if self.api_key.strip_prefix('$').is_some() {
            Ok(std::env::var(&self.api_key)?)
        } else {
            Ok(self.api_key.clone())
        }
    }
}
```
**Mentor:** Caught a subtle runtime bug: `.strip_prefix('$').is_some()` discards the stripped slice, so `&self.api_key` still has the `$` (`"$DEEPSEEK_API_KEY"`) when passed to `std::env::var`. Switching to `if let Some(var) = self.api_key.strip_prefix('$')` captures `"DEEPSEEK_API_KEY"`.

**Learner:** Fixed it, then requested hardening with `SecretString` (choosing the `secret-string` crate after discussing Rust's **Orphan Rule** and why `impl Debug` on an external crate's type is forbidden).

**Learner:**
> `hint why need let key = if let Some(var) — I don't understand the grammar here`

**Mentor:** Explained that in Rust, `if` is an **expression** (evaluates to a value), and why there are two `let`s (`let key = ...` declares the variable; `if let Some(var) = ...` pattern-matches the `Option`).

**Learner (hitting a scope error in `else`, then catching it themselves 19 seconds later!):**
> `line 27 why cannot find var_name in this scope`  
> `oh i know only var_name none can we go into else`

**Learner (final `resolve_api_key` with expression-style `if / else` return & empty-key guard):**
```rust
impl ProviderConfig {
    pub fn resolve_api_key(&self) -> Result<SecretString<String>, Box<dyn std::error::Error>> {
        let key = if let Some(var_name) = self.api_key.strip_prefix("$") {
            SecretString::new(std::env::var(var_name)?)
        } else {
            SecretString::new(self.api_key.clone())
        };
        if key.value().trim().is_empty() {
            Err("API key is empty".into())
        } else {
            Ok(key)
        }
    }
}
```

---

### Architectural Pause — Splitting into `src/config.rs`
**Learner:**
> `before I start, do you think I can separate ModelConfig to another file? for a serious project?`

**Mentor:** Confirmed it was the ideal boundary and introduced Rust's `mod config;` + private-by-default (`pub`) rules—highlighting that leaving `ProviderConfig.api_key` **private** forces callers to go through `resolve_api_key()`.  
**Learner:** Extracted `src/config.rs` and added `mod config;` in `src/main.rs`.

---

## Milestone 2: DeepSeek Chat Wire Types

### Steps 7–9 — `Role`, `Message`, `ChatRequest`
- Learner wrote `enum Role` (`System`, `User`, `Assistant`) with `#[serde(rename_all = "lowercase")]`, `Message`, and `ChatRequest`.
- **Check-in on `Message`:** Learner asked what happens if DeepSeek returns extra fields like `"reasoning_content"` → Mentor explained `serde` ignores unknown fields by default (and `#[serde(deny_unknown_fields)]` opts into strict mode).
- **Learner's architecture question:**
  > `for different providers, do we use different ChatRequest or how to handle multiple apis?`  
  > `actually I want the trait from start now`
- **Mentor:** Pointed to `"api": "openai-completions"` in `src/models.json` — group adapters by **wire protocol** (one `OpenAiCompatClient` serves DeepSeek, OpenAI, Ollama, Groq, etc.), and hide protocol differences behind `trait LlmProvider`. Updated `PLAN.md` accordingly.

### Steps 10–11 — `Choice` & `ChatResponse`
**Learner:**
> `why not index? and why it is called choices? and check`

**Mentor:**
- Explained OpenAI's `n` parameter (multiple candidate completions → `"choices"`).
- Caught a sneaky bug in `Choice`: `finished_reason: Option<String>` instead of `finish_reason` would silently deserialize to `None` on every response!
- Answered *"can index be `u8`?"* (yes, though struct alignment padding with `String` means `u8` and `usize` occupy the same memory inside `Choice`).

**Learner:** Fixed `finish_reason`, renamed `Choices` → `Choice`, updated `index: usize`, and wrote `ChatResponse`.

---

## Milestone 3: `trait LlmProvider`, Async HTTP & Live Run

### Step 12 — `trait LlmProvider` & Lifetimes (`<'a>`)
**Learner:**
> `async — I saw people use <'a> but don't quite understand, this is a good opportunity`

**Mentor:** Unpacked lifetimes in one sentence (*a label proving a reference or `Future` won't outlive the data it borrows*), showed how modern Rust's native `async fn chat(&self, messages: &[Message])` ties the `Future` lifetime automatically, and contrasted it with explicit `Pin<Box<dyn Future<...> + 'a>>` and zero-copy `ChatRequest<'a>`.  
**Learner:** Wrote `pub trait LlmProvider` (caught and added the trailing `;` on review) → marked `[x]`.

---

### Step 13 — `Cargo.toml` (`tokio` vs `pollster`)
**Learner:**
> `Why Tokio here, not pollster?`

**Mentor:** Explained that `pollster` is a minimal executor with **no I/O reactor**, so `reqwest` (built on `hyper` + `tokio::net`) panics at runtime with `there is no reactor running`.  
**Learner:** Added `reqwest` (`json`) and `tokio` (`macros`, `rt-multi-thread`) → marked `[x]`.

---

### Steps 14 & 15 — `OpenAiCompatClient` & `impl LlmProvider`
- **Learner hit an error on `format!("{self.base_url}/chat/completions")`:** Learned `format!` inline captures only accept plain variable names, not field expressions → `format!("{}/chat/completions", self.base_url.trim_end_matches('/'))`.
- **Learner asked how to implement the HTTP status check and whether `match` applies to `!response.status().is_success()`:**
  - Clarified that `.send().await` is the `Result` (network/TLS errors), while `response.status().is_success()` is a `bool` (HTTP 401/500 is still `Ok(response)`).
  - Explained ownership order: read `let status = response.status();` (borrow) **before** `response.text().await` (moves/consumes `response`).
- **Learner's first pass at extracting the reply:** `data.choices.first().unwrap().message.clone()`.
  - Mentor flagged `.unwrap()` on untrusted network data and the unnecessary `.clone()`.
  - Learner asked *"what is the suitable error message?"* → included `self.model` and `data.id` using `let Some(first) = data.choices.into_iter().next() else { ... };`.

---

### Step 16 — `#[tokio::main] async fn main()` & Live Result
**Learner (hitting a type error on `let model_config = config::load_models_config(model_config_path)?;`):**
> `yeah but they didn't return yet I am just adding content to a variable`

**Mentor:** Showed the expansion of `?` — even inside a `let` assignment, `?` inserts a hidden `return Err(e.into())` on the error path, which requires `async fn main() -> Result<(), Box<dyn Error>>`!

**Learner:** Fixed `main()`, simplified `&msgs.as_slice().try_into().unwrap()` to `&msgs` (deref coercion `&Vec<Message>` → `&[Message]`), and ran `cargo run`:

> *"Thank you haha and this is the response (though feels not evil enough lol):"*
> ```text
> Running `target\debug\my_agent.exe`
> Yes. Let’s treat this as a short course. I’ll start with the conceptual core, then give you the mathematical skeleton and a learning roadmap.
>
> ## The one-sentence version
>
> **General relativity says gravity is not a force acting in a fixed space; it is the curvature of a dynamical four-dimensional spacetime, and freely falling objects follow the straightest possible paths in that curved spacetime.**
> ...
> ```

---

## Outcome
Every single item in `PLAN.md` reached `[x]`, the program compiled cleanly with zero `.unwrap()`s and ran against DeepSeek's live API, and the learner walked away with working mental models of `serde`, ownership/borrowing, `Result`/`?`, `SecretString`, Rust modules, `trait` design, lifetimes, and async `tokio` + `reqwest`.
