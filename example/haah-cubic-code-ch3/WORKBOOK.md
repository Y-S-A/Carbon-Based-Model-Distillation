# Workbook: *Lattice Quantum Codes and Exotic Topological Phases of Matter* (Jeongwan Haah, 2013)

> This workbook records only your own verified answers, cleanly typeset in Markdown/LaTeX as we progress through [STUDY_PLAN.md](./STUDY_PLAN.md).

---

## Chapter 3: Algebraic Formulation for Translationally Invariant Codes (§3.3–§3.5)

### Milestone 1: Topological Order & Exactness (§3.3)

#### Unit 1: Exactness of the Code Complex (§3.3, Def. 3.5)
- **Question:** What does $\ker \epsilon = \mathrm{im}\,\sigma$ mean physically on the infinite lattice, and why does the 1D Ising model fail exactness?
- **Answer:**
  - Since $\ker \epsilon$ consists of finitely supported Pauli operators creating no excitations and $\mathrm{im}\,\sigma$ is the stabilizer module, $\ker \epsilon = \mathrm{im}\,\sigma$ means there are **no nontrivial local (finitely supported) logical operators**.
  - For the 1D Ising model ($\sigma = \begin{pmatrix} 0 \\ 1+x \end{pmatrix}$, $\epsilon = \begin{pmatrix} 1+\bar{x} & 0 \end{pmatrix}$), the single-site operator $Z_i$, represented by $v = x^i \begin{pmatrix} 0 \\ 1 \end{pmatrix} \in P$, satisfies $\epsilon(v) = 0$ but $v \notin \mathrm{im}\,\sigma$ (since $x^i$ is not divisible by $1+x$ in $\mathbb{F}_2[x,\bar{x}]$). Thus $v \in \ker\epsilon \setminus \mathrm{im}\,\sigma$, so the 1D Ising model is not exact.

#### Unit 2: Topological Order vs. Local Topological Order (§3.3, Def. 3.6–3.7, Eq. 3.1–3.2)
- **Question:** For a Pauli operator $O$ supported on a diamond $A$ commuting with every term of $H(L)$ inside $A^b$, what is the difference between Eq. (3.1) and Eq. (3.2)?
- **Answer:**
  - Since $\Pi_{\mathcal{S}} O \Pi_{\mathcal{S}} \propto \Pi_{\mathcal{S}}$ (for commuting $O$) holds iff $O$ is a product of stabilizers in $\mathcal{S}$ up to $\pm 1, \pm i$:
    - **Eq. (3.1)** ($\Pi_L O \Pi_L \propto \Pi_L$) only requires $O$ to be a product of terms in $H(L)$ anywhere on the whole lattice.
    - **Eq. (3.2)** ($\Pi_{A^b} O \Pi_{A^b} \propto \Pi_{A^b}$) strengthens this by requiring $O$ to be a product of terms in $H(L)$ supported strictly **inside $A^b$**.

#### Unit 3: Why Exactness $\iff$ Local Topological Order (§3.3, Lemma 3.3.1)
- **Question:** Why isn't exactness ($v = \sum_i c_i \sigma_i$ for some $c_i \in R$) alone immediately enough for local topological order, and how does the Laurent-polynomial Gröbner basis division algorithm bridge the gap?
- **Answer:**
  - Exactness alone places no bound on the exponents (absolute degree) of $c_i \in R$, whereas local topological order requires $\deg_{\mathrm{abs}}(c_i) \le r + w$ for a fixed constant $w$ independent of $r$.
  - Dividing $v$ (with $\deg_{\mathrm{abs}}(v) \le r$) by a Gröbner basis $\{g_j\}$ of $\mathrm{im}\,\sigma$ peels off outermost terms toward the origin, so every quotient coefficient $q_j$ in $v = \sum_j q_j g_j$ satisfies $\deg_{\mathrm{abs}}(q_j) \le \deg_{\mathrm{abs}}(v) \le r$.
  - Rewriting each $g_j = \sum_i a_{ji}\sigma_i$ adds at most $w = \max_{j,i} \deg_{\mathrm{abs}}(a_{ji})$ to the absolute degree; since $\{g_j\}$ is computed solely from $\sigma$ (independent of $v$ and $r$), $w$ is a fixed constant.

#### Unit 4: Determinantal Ideals, Rank & Three Kinds of Dimension (§3.3, pp. 45–46)
- **Question:** For $M = \begin{pmatrix} x+1 \\ y+1 \end{pmatrix}$ over $R = \mathbb{F}_2[x^{\pm 1}, y^{\pm 1}]$ ($D=2$), find $I_0(M), I_1(M), I_2(M)$, $\mathrm{rank}\,M$, $\dim R/I_1(M)$, $\mathrm{codim}\,I_1(M)$ (and compare with $D=3$), and distinguish the three notions of dimension.
- **Answer:**
  - $I_0(M) = R$, $I_1(M) = (x+1, y+1)$, $I_2(M) = (0)$, so $\mathrm{rank}\,M = 1$.
  - For $I = (x+1, y+1)$: the chain $(0) \subsetneq (x+1) \subsetneq (x+1, y+1)$ gives $\mathrm{codim}\,I = 2$ in both $D=2$ and $D=3$. Meanwhile, $\dim R/I = 0$ in $D=2$ (a single point $(1,1)$) and $\dim R'/I = 1$ in $D=3$ (one free $z$ variable remaining), satisfying $\dim R/I + \mathrm{codim}\,I = D$.
  - Three notions of dimension: (1) **spatial dimension** $D$, (2) **Krull dimension** of a ring ($\le D$), and (3) **vector-space dimension** $\dim_{\mathbb{F}_2}$ of an $R$-module viewed over $\mathbb{F}_2$ (distinct from the *rank* $n$ of a free module $R^n$).

#### Unit 5: Buchsbaum–Eisenbud Constraints on Exact Codes (§3.3, Prop. 3.3.2 & Remark 3.2)
- **Question:** Show $\overline{I_k(\sigma)} = I_k(\epsilon)$ (hence $\mathrm{rank}\,\epsilon = \mathrm{rank}\,\sigma$), and use Prop. 3.3.2 on $\cdots \to G \xrightarrow{\sigma} P \xrightarrow{\epsilon} E$ to deduce $\mathrm{rank}\,\sigma = q$, $t \ge q$, and $I_q(\sigma) \neq R \implies \mathrm{codim}\,I_q(\sigma) \ge 2$.
- **Answer:**
  - Since $\epsilon = \sigma^\dagger \lambda_q = \overline{\sigma}^T \lambda_q$ with $\lambda_q$ invertible, transposition preserves minors, and the antipode is a ring automorphism:
    $$I_k(\epsilon) = I_k(\overline{\sigma}^T \lambda_q) = I_k(\overline{\sigma}^T) = I_k(\overline{\sigma}) = \overline{I_k(\sigma)}.$$
    Since $\overline{I_k(\sigma)} \neq (0) \iff I_k(\sigma) \neq (0)$, it follows that $\mathrm{rank}(\epsilon) = \mathrm{rank}(\sigma)$.
  - Applying Prop. 3.3.2 to $F_2 = G \xrightarrow{\phi_2 = \sigma} F_1 = P \xrightarrow{\phi_1 = \epsilon} F_0 = E$:
    - **(a)** $2q = \mathrm{rank}(P) = \mathrm{rank}(\sigma) + \mathrm{rank}(\epsilon) = 2\,\mathrm{rank}(\sigma) \implies \mathrm{rank}(\sigma) = q$.
    - **(b)** Since $\sigma$ is $2q \times t$, if $t < q$ then $I_q(\sigma) = (0)$, contradicting $\mathrm{rank}(\sigma) = q$; hence $t \ge q$.
    - **(c)** At $k = 2$, either $I_q(\sigma) = (1) = R$ or $\mathrm{codim}\,I_q(\sigma) \ge 2$. Thus $I_q(\sigma) \neq R \implies \mathrm{codim}\,I_q(\sigma) \ge 2$.

---

### Milestone 2: Ground-State Degeneracy & Algebraic Varieties (§3.4)

#### Unit 6: Periodic Boundary Conditions & Logical Homology $K(L)$ (§3.4, pp. 47–48)
- **Question:** Why does quotienting by $\mathfrak{b}_L = (x_1^L-1,\dots,x_D^L-1)$ impose periodic boundary conditions, why does $K(L) = \ker\epsilon_L / \mathrm{im}\,\sigma_L$ classify distinct logical Pauli actions, and why is $\dim_{\mathbb{F}_2} K(L) = 2k$ even with degeneracy $2^k$?
- **Answer:**
  - In $R/\mathfrak{b}_L$, $x_i^n - x_i^{n-L} = x_i^{n-L}(x_i^L - 1) = 0 \implies x_i^n = x_i^{n-L}$, enforcing periodicity of length $L$ along every direction.
  - Operators in $\ker\epsilon_L = (\mathrm{im}\,\sigma_L)^\perp$ create no excitations; those outside $\mathrm{im}\,\sigma_L$ are not stabilizers and act nontrivially on the ground space. Quotienting by $\mathrm{im}\,\sigma_L$ identifies operators differing by a stabilizer (which have the same action on the ground space).
  - Since $\ker\epsilon_L = (\mathrm{im}\,\sigma_L)^\perp$ in the non-degenerate symplectic space $P/\mathfrak{b}_L P$ of dimension $2qL^D$:
    $$\dim_{\mathbb{F}_2}\ker\epsilon_L + \dim_{\mathbb{F}_2}\mathrm{im}\,\sigma_L = \dim_{\mathbb{F}_2}(P/\mathfrak{b}_L P) = 2qL^D \;\text{(even)},$$
    so $\dim_{\mathbb{F}_2} K(L) = \dim_{\mathbb{F}_2}\ker\epsilon_L - \dim_{\mathbb{F}_2}\mathrm{im}\,\sigma_L = 2\bigl(qL^D - \dim_{\mathbb{F}_2}\mathrm{im}\,\sigma_L\bigr) = 2k$ is even.
  - Because $K(L)$ is hyperbolic of dimension $2k$, a symplectic basis gives $k$ anticommuting logical pairs $(\bar{X}_j, \bar{Z}_j)$ ($k$ logical qubits), so the ground-state degeneracy is $2^k$.

#### Unit 7: Associated Ideal $I_q(\sigma)$ & Characteristic Dimension (§3.4, Def. 3.8 & p. 48)
- **Question:** For $0 \to R^1 \xrightarrow{\binom{x-1}{y-1}} R^2 \xrightarrow{(y-1 \;\; -x+1)} R^1$, find the associated ideal $I$, characteristic dimension $d = \dim R/I$, and zero set of $I$ in $D=2$ vs. $D=3$, and explain why $\dim_{\mathbb{F}} K(L)$ is constant in $D=2$ and linear in $L$ in $D=3$.
- **Answer:**
  - In $D=2$ ($R = \mathbb{F}[x^{\pm 1}, y^{\pm 1}]$, $q = 1$): $I = I_1(\sigma) = (x-1, y-1)$, $R/I \cong \mathbb{F}$, so $d = \dim R/I = 0$. The zero set of $I$ is the single point $(1,1)$, so imposing $\mathfrak{b}_L = (x^L-1, y^L-1)$ gives a constant number of compatible solutions independent of $L$ (hence constant $\dim_{\mathbb{F}} K(L)$).
  - In $D=3$ ($R' = \mathbb{F}[x^{\pm 1}, y^{\pm 1}, z^{\pm 1}]$): $R'/I \cong \mathbb{F}[z^{\pm 1}]$, so $d = \dim R'/I = 1$. The zero set of $I$ is the line $\{(1,1,z)\}$; imposing $z^L = 1$ leaves $L$ solutions along the line, so $\dim_{\mathbb{F}} K^{R'}(L) = 2L$ grows linearly with $L$.
