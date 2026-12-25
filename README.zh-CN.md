# Carbon-Based-Model-Distillation（碳基模型蒸馏）

[English](./README.md) | 中文

AI 可以蒸馏其他 AI，我们作为 18B 参数的碳基神经网络模型，当然也可以反过来蒸馏它们。

## 这是什么？

**碳基模型蒸馏（Carbon-Based Model Distillation）** 是一套反转常规 AI 工作流的 Agent Skills——不再眼睁睁看着 AI NTR 你的代码，或者读完 AI 总结的论文五分钟后就忘光，而是把 AI 的心智模型、推导思路和直觉，**每次一个原子单元**，直接蒸馏进你自己的大脑权重里。也许有人会问：既然 AI 什么都能做，自己还有必要学吗？嗯，我也不知道，但多学点新东西总归还是好的。

**为什么“原子单元”特别适合碳基模型（你）来学习：**
1. **容易完成 → 真正的成就感：** 每个单元都足够小，一次就能做完，把硬核工程或数学推导变成像打游戏一样的闯关循环，持续提供正反馈和成就感。
2. **不会撑爆你的上下文窗口：** 人类的工作记忆有严格的 token 上限。每次只聚焦一个结构体、一个函数或一步推导，把认知负载压低，概念才能真正蒸馏进长期权重里，而不是转眼被上下文截断丢掉。

本仓库包含两个 Skill：

| Skill | 适用场景 | 工作方式 |
| --- | --- | --- |
| [`carbon-based-model-distillation`](./carbon-based-model-distillation/SKILL.md) | **编程与工程实践** | AI 只维护 `PLAN.md`。你亲手写下每一行代码——每轮一个配置步骤、结构体或函数——AI 只审查你的真实文件，绝不代写或修改代码。 |
| [`carbon-based-paper-distillation`](./carbon-based-paper-distillation/SKILL.md) | **物理与数学论文** | AI 在 `STUDY_PLAN.md` 中梳理出论文的逻辑主干，并切分成约 1 分钟一个的原子单元（`[Object]`、`[Regime]`、`[Step]`、`[Limit]`、`[Idea]`、`[Result]`）。你用粗糙的聊天文字、语音转文字或草稿纸拍照作答；只有在你的推理通过审查后，AI 才会把你验证过的答案排版成干净的 Markdown/LaTeX 写入 `WORKBOOK.md`。整个流程结束后，`WORKBOOK.md` 会变成一份**你真的会翻回去看的 AI 生成笔记**。 |

## 仓库结构

```text
Carbon-Based-Model-Distillation/
├── carbon-based-model-distillation/
│   └── SKILL.md          # 严格“人类手写全部代码”导师模式
├── carbon-based-paper-distillation/
│   └── SKILL.md          # 1 分钟原子单元物理/数学论文导师模式
├── example/
│   ├── rust-deepseek-agent/  # 完整的端到端编程学习蒸馏示例
│   └── haah-cubic-code-ch3/  # 物理与数学论文蒸馏示例（Haah 博士论文第 3 章）
├── README.md
└── README.zh-CN.md
```

## 安装与使用

将其中一个（或两个）Skill 文件夹复制到你的 Agent skills 目录：

- **全局安装：**
  - `~/.agents/skills/carbon-based-model-distillation/SKILL.md`
  - `~/.agents/skills/carbon-based-paper-distillation/SKILL.md`
- **项目级安装：**
  - `.agents/skills/carbon-based-model-distillation/SKILL.md`
  - `.agents/skills/carbon-based-paper-distillation/SKILL.md`

然后在对话中调用对应 Skill：

> **提示：** 由于 `SKILL.md` 本身使用英文编写，如果你希望全程用中文学习，请在启动时顺便加上一句“**请用中文和我交流/教学**”。

```text
/carbon-based-model-distillation 我想学习写一个 Rust Agent，先从把 models.json 解析成结构体开始。请全程用中文教学。
```

```text
/carbon-based-paper-distillation 带我按每轮 1 分钟的原子单元精读这篇论文的第 2 节，请全程用中文讲解。
```

### 交互指令

#### 通用指令
| 指令 | 作用 |
| --- | --- |
| `check` / `done` | 审查你当前单元的成果（代码文件或论文作答） |
| `next` / `ok` | 确认学习计划（`PLAN.md` / `STUDY_PLAN.md`）或进入下一个单元 |
| `hint` | 获取一条额外提示，不直接剧透答案 |
| `explain ...` / `why ...` | 深入讲解某个概念、符号或设计权衡，不推进当前进度 |

#### 编程专用（`carbon-based-model-distillation`）
| 指令 | 作用 |
| --- | --- |
| `trace` | 用一个具体输入逐步手动推演（dry-run）你当前写的代码 |

#### 论文专用（`carbon-based-paper-distillation`）
| 指令 | 作用 |
| --- | --- |
| `toy` | 把当前单元缩小到一个极简具体例子（如一维、$N=2$、小数字）来建立直觉 |
| `limit` | 在极端物理或数学极限下对当前公式做量纲/合理性检验 |
| `zoom in` / `zoom out` | 把难点拆成更小的 1 分钟子问题，或跳过你已经熟练的常规代数推导 |

---

## 真实案例

- **编程：** [从零手写一个 Rust DeepSeek Agent 客户端](./example/rust-deepseek-agent/CONVERSATION.md)
- **论文：** [精读 Haah 博士论文第 3 章——格点量子码的代数表述](./example/haah-cubic-code-ch3/CONVERSATION.md)（[`STUDY_PLAN.md`](./example/haah-cubic-code-ch3/STUDY_PLAN.md) · [`WORKBOOK.md`](./example/haah-cubic-code-ch3/WORKBOOK.md)）

---

## 许可证

[MIT License (No Claude Edition)](./LICENSE) — 既然 Anthropic 不允许别人蒸馏他们的模型，作为一个遵纪守法的 18B 碳基模型，我们应当严格遵守规则。请不要使用本仓库的 Skill 把 Claude 蒸馏进你的大脑里。
