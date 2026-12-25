# Distillation Transcript: Reading Haah's PhD Thesis (Chapter 3, §3.3–§3.4)

> **Cold-start benchmark:** **Second-year PhD student**, **zero prior commutative algebra training** (comfortable with basic algebra, new to Gröbner bases, determinantal ideals, Krull dimension, and Buchsbaum–Eisenbud).  
> Starting right after §3.2 of Jeongwan Haah's 200-page PhD thesis, *Lattice quantum codes and exotic topological phases of matter* (arXiv:1305.6973), the silicon mentor sliced Chapter 3 into ~1-minute atomic units in [`STUDY_PLAN.md`](./STUDY_PLAN.md). The learner answered using rough chat text, voice-to-text, and handwritten iPad scratch notes—never once typing LaTeX—and only after each unit's reasoning was verified did the mentor typeset it cleanly into [`WORKBOOK.md`](./WORKBOOK.md).
>
> Below is the real, compacted conversation transcript showing [`carbon-based-paper-distillation`](../../carbon-based-paper-distillation/SKILL.md) in action turn by turn.

---

## Setting the Ground Rules

**Learner:**  
> `/carbon-based-paper-distillation` start learning this paper. I have already understand 3.2 and continue learning with a plan and my work book.

**Mentor:**  
Read the thesis and mapped out [`STUDY_PLAN.md`](./STUDY_PLAN.md) starting at §3.3, slicing Chapter 3 (§3.3–§3.5) into 16 one-minute units across three milestones:
1. **Milestone 1 (§3.3, Units 1–5):** Exactness $\iff$ local topological order, Laurent-polynomial Gröbner bases, determinantal ideals, Krull dimension, and Buchsbaum–Eisenbud.
2. **Milestone 2 (§3.4, Units 6–11):** Periodic boundary conditions $\mathfrak{b}_L$, logical homology $K(L)$, localization at primes, and variety-point counting ($L^d$ scaling).
3. **Milestone 3 (§3.5, Units 12–16):** 2D toric vs. Ising, infinite-support charges, fractal generators, torsion $T(\mathrm{coker}\,\epsilon)$, and recursive $O(\log R)$ separation.

Paused before assigning Unit 1 to confirm workbook filename (`WORKBOOK.md`), scope (Chapter 3), and commutative-algebra comfort level.

**Learner:**  
> The WORKBOOK.md is good, and I currently just want to learn chapter 3. For the commutative algebra comfort level, I don't understand it all, but I'm a second-year PhD student, so basic algebra is comfortable for me.

---

## Milestone 1: Topological Order & Exactness (§3.3)

### Unit 1 — Exactness of the Code Complex (§3.3, Def. 3.5)
**Mentor:** Asked (1) what $\ker \epsilon = \mathrm{im}\,\sigma$ means physically on the infinite lattice, and (2) for a concrete element in $\ker \epsilon \setminus \mathrm{im}\,\sigma$ showing why the 1D Ising model ($\sigma = \binom{0}{1+x}$, $\epsilon = (1+\bar{x}\;\;0)$) fails exactness.

**Learner's first verbal attempt:**  
> Help me write my verbal answer in the workbook that for the first one-minute question, the condition kernel of epsilon equals image of sigma means that there's no excitation.

**Mentor (refuses to typeset yet):**  
- Reinforced what's right ($\ker\epsilon =$ operators creating no excitations).
- Pointed out the missing half: $\mathrm{im}\,\sigma \subseteq \ker\epsilon$ already holds for *every* commuting Hamiltonian; exactness is the **reverse** inclusion $\ker\epsilon \subseteq \mathrm{im}\,\sigma$.

**Learner:** `Give me some hint on number one.`  
**Mentor:** Nudged via §2.2 stabilizer codes (operators in $\ker\epsilon$ are logical operators, and $P = R^{2q}$ only contains *finitely supported* operators).  
**Learner:** `So it means there's no logical operator.`  
**Mentor:** Sharpened two essential qualifiers—**nontrivial** and **local / finitely supported**—and asked for Part 2 (the 1D Ising counterexample).

**Learner (self-correcting the translation monomial 18 seconds later):**  
> `Zi whose pauli module matrix is (0,1)T`  
> `no Zi whose pauli module matrix is x^i (0,1)T`

**Mentor:** Approved! Connected $Z_i$ to the ferromagnetic local order parameter, typeset the verified answer in clean LaTeX into [`WORKBOOK.md`](./WORKBOOK.md), and marked Unit 1 `[x]`.

---

### Unit 2 — Topological Order vs. Local Topological Order (§3.3, Def. 3.6–3.7)
*(Mid-unit, the learner noticed it was helpful to know the exact reading range upfront and asked to add a **Read first** line to `SKILL.md`—which the mentor immediately adopted from Unit 2 onward.)*

**Mentor (`Read first:` §3.3, thesis pp. 42–43, Def. 3.6–3.7):** Asked for the exact difference between what Eq. (3.1) ($\Pi_L O \Pi_L \propto \Pi_L$) and Eq. (3.2) ($\Pi_{A^b} O \Pi_{A^b} \propto \Pi_{A^b}$) require of a Pauli operator $O$ supported on $A$ that commutes with every stabilizer in $A^b$.

**Learner's attempt:**  
> 3.1 means O commutes with all stabilizers supported on the whole lattice, while Equation 3.2 means O commutes with only stabilizers supported on A of B, which is diamond region + some fixed neighborhood of B.

**Mentor (catches a classic misconception without spoiling):**  
- Confirmed the right geometric contrast (**whole lattice** vs. **$A^b$**).
- Flagged the trap: *commuting* with stabilizers isn't enough for $\Pi O \Pi \propto \Pi$ (e.g., $Z_i$ in 1D Ising commutes with every stabilizer yet distinguishes the two ground states!).

**Learner:**  
> Yeah, I don't quite understand. I see that it says it requires O must be a product of terms in HL supported inside A of B, but I don't see why, especially why it comes from O commutes with every term in A of B.

**Mentor (pauses advancement to unpack *"why?"*):**  
Mapped the commuting stabilizer set $\mathcal{S}$ via a Clifford unitary (§2.2) to single-qubit $Z_1, \dots, Z_s$, so the $+1$ eigenspace is $|0\rangle^{\otimes s} \otimes \mathcal{H}_{\text{remaining}}$. Any commuting Pauli $O$ acting nontrivially on $\mathcal{H}_{\text{remaining}}$ has both $+1$ and $-1$ eigenvalues there, so $\Pi_{\mathcal{S}} O \Pi_{\mathcal{S}} \propto \Pi_{\mathcal{S}}$ holds **iff** $O$ is purely a product of elements of $\mathcal{S}$ (up to $\pm 1, \pm i$)—meaning terms anywhere in $H(L)$ for Eq. (3.1), vs. terms strictly inside $A^b$ for Eq. (3.2).

**Learner:** `Okay, I see why. Check.`  
**Mentor:** Logged Unit 2 into [`WORKBOOK.md`](./WORKBOOK.md) → marked `[x]`.

---

### Unit 3 — Why Exactness $\iff$ Local Topological Order (§3.3, Lemma 3.3.1)
**Mentor (`Read first:` §3.3, thesis pp. 43–45):** Asked why exactness ($v = \sum_i c_i \sigma_i$ for *some* $c_i \in R$) isn't immediately enough for local topological order, and what Laurent-polynomial Gröbner division buys.

**Learner (via voice-to-text):**  
> We don't know the exponent of C_i. We can only say it's locally topologically ordered when C_i have a finite exponent not exceeding omega + r for some fixed omega. And that algorithm, the Bravyi-Kitaev superfast simulation, guarantees that c_i have a finite exponent.

**Mentor:**  
- Confirmed Part 1 (exactness alone gives no bound on $\deg_{\mathrm{abs}}(c_i)$).
- Gently caught the voice-to-text slip (*Gröbner basis division*, not Bravyi–Kitaev!) and sharpened *"finite exponent"* → uniform bound $\le r + w$ split into two steps: (A) quotient degree from dividing $v$ by $\{g_j\}$, and (B) why $w$ is independent of $r$.

**Learner:** Asked for a `hint` on Step A, then answered:
> `Now it should be quotient coefficient of degree less or equal to m.`  
> `Actually, the largest exponent of m.`

**Mentor:** Confirmed $\deg_{\mathrm{abs}}(q_j) \le \deg_{\mathrm{abs}}(v) \le r$, clarified Step B (the Gröbner basis $\{g_j\}$ is computed once solely from $\sigma$, never seeing $v$ or $r$), typeset Unit 3 into [`WORKBOOK.md`](./WORKBOOK.md), and marked `[x]`.

---

### Unit 4 — Determinantal Ideals, Rank & Three Kinds of Dimension (§3.3, pp. 45–46)
**Mentor (`Read first:` §3.3, thesis pp. 45–46):** Assigned a concrete toy matrix $M = \binom{x+1}{y+1}$ over $R = \mathbb{F}_2[x^{\pm 1}, y^{\pm 1}]$ ($D=2$): compute $I_0, I_1, I_2, \mathrm{rank}\,M$, find $\dim R/I_1$ and $\mathrm{codim}\,I_1$, and name Haah's three notions of "dimension."

**Learner's first pass:**  
> `1:I0=R, I1=(x+1,y+1),I2={empty} rank M = 1. 2: p0={empty} \in p1=(x+1) \in p2=(x+1,y+1), krull dim =2. and i dont quite understand codim 3: spacial dim D, krull dim of a ring, and dim of a module, R^n the n is the dim`

**Mentor (catches two gold-mine insights before typesetting):**  
1. **The learner accidentally derived `codim` themselves!** The chain $(0) \subsetneq (x+1) \subsetneq (x+1, y+1)$ is a chain of primes *contained in* $I$ inside $R$—so its length $2$ is literally $\mathrm{codim}\,I = 2$ (not $\dim R/I$, which is the dimension of the quotient ring $R/I \cong \mathbb{F}_2$, i.e., $0$).
2. For $R^n$, $n$ is the **rank**, whereas Haah's third dimension is the **$\mathbb{F}_2$-vector-space dimension** $\dim_{\mathbb{F}_2}$.

**Learner's second pass (15 seconds later — plus a sharp follow-up question):**  
> `vector dim of R. the quick second pass: D=2 and 3, codim of I =2, while dimR/I=0 for D=2, and 1 for D=3, since you have a free z component. I dont quite understand a module as a vector space, isnt that having dim inf? since for a symplectic vecotrspace, the number of generators are the dim?`

**Mentor:**  
- Confirmed both $D=2$ and $D=3$ (`dim R/I = 0` vs. `1` from the free $z$ variable, `codim I = 2`).
- Answered the $\dim_{\mathbb{F}_2} = \infty$ question: **yes**, free $R$-modules like $R$ or $P = R^{2q}$ *do* have $\dim_{\mathbb{F}_2} = \infty$; finite $\dim_{\mathbb{F}_2}$ appears on **quotient modules** like $R/\mathfrak{b}_L$ ($\dim_{\mathbb{F}_2} = L^D$), $K(L)$ ($\dim_{\mathbb{F}_2} = 2k$), and $\mathrm{coker}\,\epsilon$ of the 2D toric code ($\dim_{\mathbb{F}_2} = 2$).
- Typeset Unit 4 into [`WORKBOOK.md`](./WORKBOOK.md) → marked `[x]`.

---

### Unit 5 — Buchsbaum–Eisenbud Constraints on Exact Codes (§3.3, Prop. 3.3.2 & Remark 3.2)
**Mentor (`Read first:` §3.3, thesis pp. 46–47):** Asked (1) why $\overline{I_k(\sigma)} = I_k(\epsilon)$ and $\mathrm{rank}\,\sigma = \mathrm{rank}\,\epsilon$, and (2) to deduce $\mathrm{rank}\,\sigma = q$, $t \ge q$, and $I_q(\sigma) \neq R \implies \mathrm{codim}\,I_q(\sigma) \ge 2$ from Prop. 3.3.2.

**Learner:** Asked `what is bar I _k` (antipode image of the ideal) and `hint on 1` (how invertible $\lambda_q$, transpose, and entry-wise antipode act on minors), then uploaded two handwritten iPad proofs:

![Unit 5 Part 1 handwritten proof](./assets/unit5-part1.jpg)

![Unit 5 Part 2 handwritten proof](./assets/unit5-part2.jpg)

**Mentor:** Approved both proofs on the first try, typeset them cleanly into [`WORKBOOK.md`](./WORKBOOK.md), gave a **Milestone 1 Recap** (including the punchline that $D=1 \implies \mathrm{codim}\,I_q(\sigma) \le 1 \implies I_q(\sigma) = R$, foreshadowing no 1D topological order), and advanced to Milestone 2.

---

## Milestone 2: Ground-State Degeneracy & Algebraic Varieties (§3.4)

### Unit 6 — Periodic Boundary Conditions & Logical Homology $K(L)$ (§3.4, pp. 47–48)
**Mentor (`Read first:` §3.4, thesis pp. 47–48):** Asked why quotienting by $\mathfrak{b}_L = (x_1^L-1,\dots,x_D^L-1)$ imposes periodic boundary conditions, why $K(L) = \ker\epsilon_L / \mathrm{im}\,\sigma_L$ classifies distinct logical Pauli actions, and why $\dim_{\mathbb{F}_2} K(L) = 2k$ is even with degeneracy $2^k$.

**Learner (uploaded handwritten iPad derivation):**

![Unit 6 handwritten proof](./assets/unit6.png)

**Mentor:**  
- Loved the learner's independent dimension-counting proof in Part 2 ($\dim\ker\epsilon_L + \dim\mathrm{im}\,\sigma_L = \dim(P/\mathfrak{b}_L P) \implies \dim K(L)$ is even), which actually pre-derived **Corollary 3.4.5**!
- Noted two tiny polishes: $2qL^D$ (not $2qL$) in $D$ dimensions, and the final link that a $2k$-dimensional hyperbolic space has $k$ anticommuting pairs $(\bar{X}_j, \bar{Z}_j)$ ($k$ logical qubits $\implies 2^k$ ground states).
- Typeset Unit 6 into [`WORKBOOK.md`](./WORKBOOK.md) → marked `[x]`.

---

### Unit 7 — Associated Ideal $I_q(\sigma)$ & Characteristic Dimension (§3.4, Def. 3.8 & p. 48)
**Mentor (`Read first:` §3.4, thesis p. 48):** Assigned the toy complex $0 \to R^1 \xrightarrow{\binom{x-1}{y-1}} R^2 \xrightarrow{(y-1\;\;-x+1)} R^1$ in $D=2$ vs. $D=3$ to connect $d = \dim R/I_q(\sigma)$ and the zero set of $I$ to constant vs. linear-in-$L$ degeneracy.

**Learner:** `I dont know how to compute R/I as an ideal`  
**Mentor:** Quick 30-second clarification—$R/I$ is a **quotient ring** (not an ideal), computed by setting every generator of $I$ to $0$: setting $x=1, y=1$ leaves $R/I \cong \mathbb{F}$ in $D=2$ ($\dim = 0$) and $R'/I \cong \mathbb{F}[z^{\pm 1}]$ in $D=3$ ($\dim = 1$).

**Learner (uploaded handwritten iPad solution):**

![Unit 7 handwritten proof](./assets/unit7.jpg)

**Mentor:** Approved (with a tiny notation polish distinguishing the variety $V(I) = \{(1,1,z)\}$ from the ideal $I = (x-1, y-1)$), typeset Unit 7 into [`WORKBOOK.md`](./WORKBOOK.md), marked `[x]`, and assigned Unit 8 (Localization, Lemma 3.4.1).

---

## Outcome (Through Unit 7)
In seven ~1-minute units, the learner went from *"I don't understand commutative algebra at all"* to independently proving the determinantal-ideal symmetry $I_k(\epsilon) = \overline{I_k(\sigma)}$, applying Buchsbaum–Eisenbud to exact stabilizer complexes, deriving the symplectic dimension count for $K(L)$, and computing Krull dimensions and codimensions of quotient rings $R/I$—while accumulating a clean, personally verified LaTeX [`WORKBOOK.md`](./WORKBOOK.md) without typing a single line of LaTeX.
