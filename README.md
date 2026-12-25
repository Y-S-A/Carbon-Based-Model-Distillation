# Carbon-Based-Model-Distillation

English | [中文](./README.zh-CN.md)

AI can distillate other ai, we as 18b carbon based neural network models, can distillate them as well.

## What Is This?

**Carbon-Based Model Distillation** is a collection of AI agent skills that flip the usual AI workflow—instead of watching an AI NTR your code or summarize papers you forget five minutes later, you distill its mental models, derivations, and intuition directly into your own head, one atomic unit at a time. Some may ask if it is still worth it to learn anything since ai can do anything. Well, idk, but still good to learn new things.

**Why atomic units work so well for a carbon-based model (you):**
1. **Easy to finish → real fulfillment:** Each unit is small enough to complete in one sitting, turning heavy engineering or math into a game-like progression loop with a steady sense of achievement.
2. **Won't overflow your context window:** Human working memory has a strict token limit. Isolating one struct, function, or derivation step at a time keeps cognitive load low so concepts actually get distilled into long-term weights instead of being dropped.

This repository contains two skills:

| Skill | Focus | How It Works |
| --- | --- | --- |
| [`carbon-based-model-distillation`](./carbon-based-model-distillation/SKILL.md) | **Coding & Engineering** | AI maintains `PLAN.md` only. You write every line of code—one config step, struct, or function per turn—and the AI reviews your real files without editing them. |
| [`carbon-based-paper-distillation`](./carbon-based-paper-distillation/SKILL.md) | **Physics & Math Papers** | AI maps the paper's logical spine in `STUDY_PLAN.md` and slices it into ~1-minute atomic units (`[Object]`, `[Regime]`, `[Step]`, `[Limit]`, `[Idea]`, `[Result]`). You answer in rough chat text, voice, or scratch-paper photos; only after approval does the AI typeset your verified reasoning in clean Markdown/LaTeX into `WORKBOOK.md`. After the whole process, your `WORKBOOK.md` will become an ai generated notebook that you will actually read. |

## Repository Structure

```text
Carbon-Based-Model-Distillation/
├── carbon-based-model-distillation/
│   └── SKILL.md          # Strict human-writes-all-code mentor
├── carbon-based-paper-distillation/
│   └── SKILL.md          # 1-minute atomic-unit physics & math paper mentor
├── example/
│   ├── rust-deepseek-agent/  # Full end-to-end code learning distillation example
│   └── haah-cubic-code-ch3/  # Physics & math paper distillation example (Haah's thesis, Ch. 3)
├── README.md
└── README.zh-CN.md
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

## Real Examples

- **Coding:** [Building a Rust DeepSeek Agent Client from Scratch](./example/rust-deepseek-agent/CONVERSATION.md)
- **Paper:** [Reading a Paper](./example/haah-cubic-code-ch3/CONVERSATION.md) ([`STUDY_PLAN.md`](./example/haah-cubic-code-ch3/STUDY_PLAN.md) · [`WORKBOOK.md`](./example/haah-cubic-code-ch3/WORKBOOK.md))

---

## License

[MIT License (No Claude Edition)](./LICENSE) — Anthropic doesn't want others distilling their models, and as a law-abiding 18B carbon-based model, we follow the rules. Please do not use these skills to distill Claude into your brain.
