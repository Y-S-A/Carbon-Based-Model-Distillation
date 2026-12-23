# Carbon-Based-Model-Distillation

AI can distillate other ai, we as 18b carbon based model, can distillate them as well.

## What Is This?

**Carbon-Based Model Distillation** is an AI agent skill (`SKILL.md`) that flips the usual AI coding workflow:

- **The AI never writes code for you.** It only maintains `PLAN.md` (the blueprint and checklist).
- **You write every line of code**—one struct, config step, or function at a time.
- **The AI acts as a senior-engineer mentor:** it explains the *why*, introduces one concept/idiom per step, reviews your real files, catches bugs and type mismatches with clear reasoning, and gates progress until you fix them yourself.

Instead of watching an AI generate code you forget five minutes later, you distill its architecture, idioms, and debugging intuition directly into your own head.

## Installation & Usage

Copy [`SKILL.md`](./SKILL.md) into your agent's skills directory:

- **Global:** `~/.agents/skills/carbon-based-model-distillation/SKILL.md`
- **Per-project:** `.agents/skills/carbon-based-model-distillation/SKILL.md`

Then invoke it in chat:

```text
/carbon-based-model-distillation I want to learn to write a Rust agent starting with parsing models.json into structs.
```

### Interactive Commands

| Command | What it does |
| --- | --- |
| `check` / `done` | Mentor reads your file(s) and reviews the current unit |
| `next` / `ok` | Approve `PLAN.md` or move to the next unit |
| `hint` | Get one extra nudge without spoiling the full solution |
| `explain ...` / `why ...` | Deep dive into a concept or tradeoff without advancing |
| `trace` | Dry-run your code step-by-step on a concrete input |

---

## Real Example: Parsing `models.json` into Rust Structs

Below is an actual learning session where a learner built the configuration layer of a Rust AI agent (`my_agent`) from scratch without the AI writing a single line of Rust.

### The Target File (`src/models.json`)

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

### Phase 1: Blueprint in `PLAN.md`

Instead of dumping a finished parser, the mentor mapped out an **inside-out** checklist in `PLAN.md`:

```markdown
### Milestone 0: Dependencies for JSON Parsing
- [ ] `Cargo.toml` — Add `serde` with `features = ["derive"]` alongside `serde_json`.

### Milestone 1: Parsing `src/models.json` into Structs
- [ ] `ModelConfig` struct — One item in `"models"` (`id`, `name`, `reasoning`).
- [ ] `ProviderConfig` struct — One provider entry (`baseUrl`, `api`, `apiKey`, `models`) using `camelCase` serde mapping.
- [ ] `ModelsConfig` struct — Top-level root object holding `providers: HashMap<String, ProviderConfig>`.
- [ ] `load_models_config` function — Opens/reads a JSON file path and deserializes it into `ModelsConfig`, returning `Result`.
```

### Phase 2 & 3: One Unit Per Turn (Review Loop)

#### Turn 1 — `Cargo.toml` (`serde` vs `serde_json`)
- **Mentor explains *why*:** `serde_json` only implements the JSON format; `serde` with `features = ["derive"]` provides `#[derive(Deserialize)]`.
- **Learner adds:** `serde = { version = "1.0.230", features = ["derive"] }` and replies `check`.
- **Mentor verifies** `Cargo.toml` and marks Milestone 0 `[x]`.

#### Turn 2 — `ModelConfig` (`String` vs `str`)
- **Mentor explains *why*:** The learner's earlier sketch used `base_url: str`, which doesn't compile in a struct because `str` is unsized. Structs that own parsed JSON text need `String`.
- **Learner writes** `ModelConfig` in `src/main.rs` and replies `check`:
  ```rust
  #[derive(Debug, Deserialize)]
  struct ModelConfig {
      id: String,
      name: String,
      reasoning: bool,
  }
  ```
- **Mentor approves** and marks `ModelConfig` `[x]`.

#### Turn 3 — `ProviderConfig` (Catching a Real Bug Before Moving On)
- **Mentor introduces:** `#[serde(rename_all = "camelCase")]` (bridging `"baseUrl"`/`"apiKey"` to Rust `snake_case`) and `Vec<ModelConfig>` for JSON arrays.
- **Learner's first attempt:**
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
- **Mentor reviews without editing the file:**
  1. Reinforces what's right (`#[derive(Debug, Deserialize)]`, `#[serde(rename_all = "camelCase")]`, the three `String` fields).
  2. Catches the type bug: `models: ModelConfig` expects a single JSON object `{ ... }`, whereas `"models"` in JSON is an array `[...]`, which would fail at runtime with `invalid type: sequence, expected struct ModelConfig` → needs `Vec<ModelConfig>`.
  3. Points out the `ProvierConfig` typo.
- **Learner fixes both lines themselves** and replies `check` → mentor verifies and marks `ProviderConfig` `[x]`.

#### Turn 4 — `ModelsConfig` (Dynamic Keys with `HashMap`)
- **Mentor explains the tradeoff:** Why `providers: HashMap<String, ProviderConfig>` beats hardcoding a `deepseek` field when building a multi-provider agent—and pauses for the learner to write it.
