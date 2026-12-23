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

## Real Example 1 (Coding): Parsing `models.json` into Rust Structs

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

---

## Real Example 2 (Paper): Studying Haah's Thesis (§3.3 Topological Order & Exactness)

Below is an actual learning session where a second-year PhD student used `/carbon-based-paper-distillation` to work through Chapter 3 of Jeongwan Haah's PhD thesis, *Lattice quantum codes and exotic topological phases of matter* (arXiv:1305.6973), picking up right after §3.2—replying mostly via rough plain text and voice-to-text while the AI typeset only their verified answers into `WORKBOOK.md`.

### Phase 1: Living Study Map (`STUDY_PLAN.md`)

Instead of summarizing Chapter 3, the mentor mapped the thesis's logical spine in `STUDY_PLAN.md`, sliced §3.3–§3.5 into 16 one-minute units, and paused to confirm scope (Chapter 3), workbook filename (`WORKBOOK.md`), and commutative-algebra familiarity:

```markdown
### Milestone 1: Topological Order & Exactness (§3.3, pp. 42–47)
- [ ] **Unit 1** `[Object]` (§3.3, Def. 3.5): Interpret exactness ($\ker \epsilon = \mathrm{im}\,\sigma$) physically on the infinite lattice and check why it is invariant under Def. 3.2 equivalence.
- [ ] **Unit 2** `[Object]` (§3.3, Def. 3.6–3.7, Eq. 3.1–3.2): Contrast topological order with *local* topological order ($\Pi_{A^b} O \Pi_{A^b} \propto \Pi_{A^b}$) for a Pauli operator $O$ supported on $A$.
- [ ] **Unit 3** `[Idea]` (§3.3, Lemma 3.3.1, pp. 43–45): Explain why exactness $\iff$ local topological order, focusing on what Laurent-polynomial Gröbner bases (cone decomposition + degree-bounded division) buy in the $\Rightarrow$ proof.
- [ ] **Unit 4** `[Object]` (§3.3, pp. 45–46): Define $I_k(M)$, matrix rank over a ring, and Krull dimension ($\dim R/I + \mathrm{codim}\,I = D$).
- [ ] **Unit 5** `[Result]` (§3.3, Prop. 3.3.2 & Remark 3.2): Apply Buchsbaum–Eisenbud to deduce $\mathrm{rank}\,\sigma = q$, $t \ge q$, and $\mathrm{codim}\,I_q(\sigma) \ge 2$.
```

### Phase 2 & 3: One ~1-Minute Unit Per Turn (Review + Typesetting Loop)

#### Unit 1 — Exactness of the Code Complex (§3.3, Def. 3.5)
- **Learner's first verbal attempt:** *"The condition kernel of epsilon equals image of sigma means that there's no excitation."*
- **Mentor holds off on writing to `WORKBOOK.md`:** Reinforces what's right ($\ker\epsilon =$ operators creating no excitations), but points out that $\mathrm{im}\,\sigma \subseteq \ker\epsilon$ already holds for *every* commuting Hamiltonian—exactness is the reverse inclusion $\ker\epsilon \subseteq \mathrm{im}\,\sigma$.
- **Learner asks for a `hint`**, then refines to *"no logical operator."*
- **Mentor sharpens two qualifiers** (*nontrivial* and *finitely supported / local*) and asks for the 1D Ising counterexample.
- **Learner supplies the counterexample** (and self-corrects the translation factor on the fly): *"Z_i whose Pauli module matrix is $x^i (0,1)^T$."*
- **Mentor approves**, typesets the verified answer in clean LaTeX into `WORKBOOK.md`, and marks Unit 1 `[x]`.

#### Unit 2 — Topological Order vs. Local Topological Order (§3.3, Def. 3.6–3.7)
- **Mentor starts with an explicit `Read first` pointer** (thesis pp. 42–43, Def. 3.6 through the paragraph below Def. 3.7).
- **Learner's attempt:** Contrasts the two regions (whole lattice vs. $A^b$), but frames both as *commuting with* stabilizers rather than *being a product of* stabilizers—and explicitly asks **why** $\Pi_{A^b} O \Pi_{A^b} \propto \Pi_{A^b}$ forces $O$ to be a product of terms inside $A^b$.
- **Mentor pauses advancement** to unpack the stabilizer-code basis change from §2.2 ($|0\rangle^{\otimes s}\otimes\mathcal{H}_{\text{remaining}}$): any Pauli acting nontrivially on $\mathcal{H}_{\text{remaining}}$ has both $+1$ and $-1$ eigenvalues, so acting as a scalar forces $O$ to be a product of the stabilizers defining the projector.
- **Learner confirms it clicks** → mentor logs Unit 2 into `WORKBOOK.md` and marks it `[x]`.

#### Unit 3 — Why Exactness $\iff$ Local Topological Order (§3.3, Lemma 3.3.1)
- **Learner replies via voice-to-text:** Correctly diagnoses that exactness alone doesn't bound the exponents of $c_i$ in $v = \sum_i c_i \sigma_i$, whereas local topological order requires exponents bounded by $w + r$.
- **Mentor gently corrects a voice-to-text slip** and guides a quick 2-step check: (A) Gröbner division peels off outermost terms toward the origin so quotient degrees stay $\le \deg_{\mathrm{abs}}(v) \le r$, and (B) rewriting Gröbner basis elements back into columns of $\sigma$ adds a fixed constant $w$ because the basis depends solely on $\sigma$.
- **Mentor typesets Unit 3 into `WORKBOOK.md`** and advances to Unit 4.

### Resulting `WORKBOOK.md` Excerpt (Typeset Only After Approval)

```markdown
#### Unit 1: Exactness of the Code Complex (§3.3, Def. 3.5)
- **Question:** What does $\ker \epsilon = \mathrm{im}\,\sigma$ mean physically on the infinite lattice, and why does the 1D Ising model fail exactness?
- **Answer:**
  - Since $\ker \epsilon$ consists of finitely supported Pauli operators creating no excitations and $\mathrm{im}\,\sigma$ is the stabilizer module, $\ker \epsilon = \mathrm{im}\,\sigma$ means there are **no nontrivial local (finitely supported) logical operators**.
  - For the 1D Ising model ($\sigma = \begin{pmatrix} 0 \\ 1+x \end{pmatrix}$, $\epsilon = \begin{pmatrix} 1+\bar{x} & 0 \end{pmatrix}$), the single-site operator $Z_i$, represented by $v = x^i \begin{pmatrix} 0 \\ 1 \end{pmatrix} \in P$, satisfies $\epsilon(v) = 0$ but $v \notin \mathrm{im}\,\sigma$ (since $x^i$ is not divisible by $1+x$ in $\mathbb{F}_2[x,\bar{x}]$). Thus $v \in \ker\epsilon \setminus \mathrm{im}\,\sigma$, so the 1D Ising model is not exact.
```
