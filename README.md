# Carbon-Based-Model-Distillation

AI can distillate other ai, we as 18b carbon based model, can distillate them as well.

## What Is This?

**Carbon-Based Model Distillation** is a collection of AI agent skills that flip the usual AI workflow—instead of watching an AI generate code or summarize papers you forget five minutes later, you distill its mental models, derivations, and intuition directly into your own head, one atomic unit at a time.

This repository contains two skills:

| Skill | Focus | How It Works |
| --- | --- | --- |
| [`carbon-based-model-distillation`](./carbon-based-model-distillation/SKILL.md) | **Coding & Engineering** | AI maintains `PLAN.md` only. You write every line of code—one config step, struct, or function per turn—and the AI reviews your real files without editing them. |
| [`carbon-based-paper-distillation`](./carbon-based-paper-distillation/SKILL.md) | **Physics & Math Papers** | AI maps the paper's logical spine in `STUDY_PLAN.md` and slices it into ~1-minute atomic units (`[Object]`, `[Regime]`, `[Step]`, `[Limit]`, `[Idea]`, `[Result]`). You answer in rough chat text, voice, or scratch-paper photos; only after approval does the AI typeset your verified reasoning in clean Markdown/LaTeX into `WORKBOOK.md`. |

## Repository Structure

```text
Carbon-Based-Model-Distillation/
├── carbon-based-model-distillation/
│   └── SKILL.md          # Strict human-writes-all-code mentor
├── carbon-based-paper-distillation/
│   └── SKILL.md          # 1-minute atomic-unit physics & math paper mentor
└── README.md
```

## Installation & Usage

Copy either (or both) skill folders into your agent's skills directory:

- **Global:**
  - `~/.agents/skills/carbon-based-model-distillation/SKILL.md`
  - `~/.agents/skills/carbon-based-paper-distillation/SKILL.md`
- **Per-project:**
  - `.agents/skills/carbon-based-model-distillation/SKILL.md`
  - `.agents/skills/carbon-based-paper-distillation/SKILL.md`

Then invoke a skill in chat:

```text
/carbon-based-model-distillation I want to learn to write a Rust agent starting with parsing models.json into structs.
```

```text
/carbon-based-paper-distillation Walk me through Section 2 of this paper one 1-minute unit at a time.
```

### Interactive Commands

#### Shared Commands
| Command | What it does |
| --- | --- |
| `check` / `done` | Review your current unit (code file or paper answer) |
| `next` / `ok` | Approve the plan (`PLAN.md` / `STUDY_PLAN.md`) or move to the next unit |
| `hint` | Get one extra nudge without spoiling the answer |
| `explain ...` / `why ...` | Deep dive into a concept, notation, or tradeoff without advancing |

#### Coding-Specific (`carbon-based-model-distillation`)
| Command | What it does |
| --- | --- |
| `trace` | Dry-run your code step-by-step on a concrete input |

#### Paper-Specific (`carbon-based-paper-distillation`)
| Command | What it does |
| --- | --- |
| `toy` | Shrink the current unit to a minimal concrete example (e.g., 1D, $N=2$, small numbers) |
| `limit` | Sanity-check the current equation in an extreme physical or mathematical limit |
| `zoom in` / `zoom out` | Split a hard step into smaller 1-minute sub-questions, or skip routine algebra you already know |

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
