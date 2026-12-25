# Study Plan: *Lattice Quantum Codes and Exotic Topological Phases of Matter* (Jeongwan Haah, 2013)

**Scope:** Chapter 3 (§3.3–§3.5) | **Workbook:** [WORKBOOK.md](./WORKBOOK.md)
**Starting Point:** Chapters 1–2 and Sections 3.1–3.2 already understood (Pauli module $P = R^{2q}$, antipode $\bar{\cdot}$ and $\dagger$, commutation value $\langle a,b\rangle = \mathrm{tr}(a^\dagger \lambda_q b)$, complex $G \xrightarrow{\sigma} P \xrightarrow{\epsilon} E$ with $\epsilon = \sigma^\dagger \lambda_q$, and Hamiltonian equivalence under symplectic transformations, coarse-graining, and ancillas).

---

## Central Question & Punchline
Can a 3D local, translationally invariant gapped spin Hamiltonian serve as a **self-correcting quantum memory** at finite temperature? Haah develops a commutative-algebra framework over Laurent polynomial rings $R = \mathbb{F}_2[x_1^{\pm 1},\dots,x_D^{\pm 1}]$ to classify translationally invariant stabilizer codes and discovers the **3D cubic code**—a topologically ordered phase with immobile point-like excitations ("fractons") created at the corners of fractal operators, obeying a **no-strings rule** that yields a logarithmic energy barrier $\Omega(\log L)$ and a partial self-correcting memory time $T_{\mathrm{mem}} = e^{\Omega(\beta^2)}$ (for $L \le e^{c'\beta}$).

---

## Logical Dependency Spine
1. **Algebraic Dictionary (§3.1–3.2, *mastered*):** Translation-invariant Pauli Hamiltonian $\leftrightarrow$ chain complex $G \xrightarrow{\sigma} P \xrightarrow{\epsilon} E$ over $R = \mathbb{F}_2[\mathbb{Z}^D]$; phase equivalence $\leftrightarrow$ symplectic ops + coarse-graining + ancillas.
2. **Exactness & Topological Order (§3.3):** Local topological order $\iff$ exactness ($\ker \epsilon = \mathrm{im}\,\sigma$); Buchsbaum–Eisenbud constrains $\mathrm{rank}\,\sigma = q$ and $\mathrm{codim}\,I_q(\sigma) \ge 2$.
3. **Ground-State Degeneracy (§3.4):** Periodic boundary conditions $\mathfrak{b}_L$ produce logical operators $K(L) = \ker \epsilon_L / \mathrm{im}\,\sigma_L$; localization links $K(L)$ to points on the algebraic variety of $I_q(\sigma)$ (characteristic dimension $d = \dim R/I_q(\sigma)$).
4. **Charges & Fractals (§3.5):** Point-like topological charges $\leftrightarrow$ torsion submodule $T(\mathrm{coker}\,\epsilon)$; zero-divisors on $\mathrm{coker}\,\epsilon$ generate self-similar fractal operators with $O(\log R)$ separation energy.
5. **Dimensional Constraints (Ch. 4):** 1D $\to$ Ising chains only; 2D $\to$ finite mobile charges on strings; 3D $\to$ point-like charges unavoidable, and constant degeneracy forces string operators.
6. **The 3D Cubic Code (Ch. 5):** No-strings rule $\to$ exhaustive search $\to$ cubic code ($f = 1+x+y+z$, $g = 1+xy+yz+zx$), exact $k(L)$, bifurcating RG ($A \to A\oplus B$, $B \to B\oplus B$), smooth thermal partition function.
7. **Energy Landscape, Decoding & Thermal Memory (Ch. 6–8):** No-strings rule $\implies$ $\Omega(\log L)$ energy barrier & superlinear distance $\to$ RG/broom decoder with positive threshold $\to$ Davies Lindbladian memory time $T_{\mathrm{mem}} \ge e^{cc'\beta^2}$.

---

## Core Mental Models & Tools
- **Homological / Exactness Lens:** Commutativity is $\epsilon \circ \sigma = 0$; topological order (no local logical operators) is exactness $\ker \epsilon = \mathrm{im}\,\sigma$; logical operators on a torus are homology $K(L) = \ker \epsilon_L / \mathrm{im}\,\sigma_L$.
- **Determinantal Ideals & Codimension:** $I_q(\sigma)$ encodes where the stabilizer map drops rank; Buchsbaum–Eisenbud ties exactness length to $\mathrm{codim}\,I_q(\sigma)$, which bounds degeneracy scaling $L^d$.
- **Localization at Primes:** Turning non-zero elements outside a prime $\mathfrak{m}$ into units reduces matrix equations over $R$ to linear algebra over fields/local rings, isolating which "points" on the variety contribute to $K(L)$.
- **Torsion = Charges & Formal Power Series:** Annihilating a charge by a polynomial $f$ ($fv \in \mathrm{im}\,\epsilon$) lets you iterate $f^{2^n-1}$ to push partner excitations to infinity (converging in $\mathbb{F}_2[[x_1,\dots,x_D]]$).
- **Scale-Invariant RG:** Coarse-graining rings ($x' = x^L$), error-path RG (Ch. 6), and cluster-decoding RG (Ch. 7) turn local rules into global bounds.

---

## Ordered 1-Minute Unit Checklist

### Prior Foundations (Already Mastered)
- [x] **Ch. 1–2 & §3.1–3.2:** Pauli symplectic space, stabilizer/subsystem codes, cleaning lemma, Pauli module $P = R^{2q}$, complex $G \xrightarrow{\sigma} P \xrightarrow{\epsilon} E$, equivalent Hamiltonians.

### Milestone 1: Topological Order & Exactness (§3.3, pp. 42–47)
- [x] **Unit 1** `[Object]` (§3.3, Def. 3.5): Interpret exactness ($\ker \epsilon = \mathrm{im}\,\sigma$) physically on the infinite lattice and check why it is invariant under Def. 3.2 equivalence.
- [x] **Unit 2** `[Object]` (§3.3, Def. 3.6–3.7, Eq. 3.1–3.2): Contrast topological order with *local* topological order ($\Pi_{A^b} O \Pi_{A^b} \propto \Pi_{A^b}$) for a Pauli operator $O$ supported on $A$.
- [x] **Unit 3** `[Idea]` (§3.3, Lemma 3.3.1, pp. 43–45): Explain why exactness $\iff$ local topological order, focusing on what Laurent-polynomial Gröbner bases (cone decomposition + degree-bounded division) buy in the $\Rightarrow$ proof.
- [x] **Unit 4** `[Object]` (§3.3, pp. 45–46): Define the $k$-th determinantal ideal $I_k(M)$, matrix rank over a ring, and Krull dimension ($\dim R/I + \mathrm{codim}\,I = D$), distinguishing the thesis's three notions of "dimension."
- [x] **Unit 5** `[Result]` (§3.3, Prop. 3.3.2 & Remark 3.2): Apply Buchsbaum–Eisenbud to $G \xrightarrow{\sigma} P \xrightarrow{\epsilon} E$ to deduce $\mathrm{rank}\,\sigma = q$, $t \ge q$, and $\mathrm{codim}\,I_q(\sigma) \ge 2$ when $I_q(\sigma) \neq R$.

### Milestone 2: Ground-State Degeneracy & Algebraic Varieties (§3.4, pp. 47–54)
- [x] **Unit 6** `[Object]` (§3.4, pp. 47–48): Explain how $\mathfrak{b}_L = (x_1^L-1,\dots,x_D^L-1)$ imposes periodic boundary conditions and why $K(L) = \ker \epsilon_L / \mathrm{im}\,\sigma_L$ is hyperbolic of even $\mathbb{F}_2$-dimension $2k$ (degeneracy $2^k$).
- [x] **Unit 7** `[Object]` (§3.4, Def. 3.8 & p. 48 examples): Define the associated ideal $I_q(\sigma)$ and characteristic dimension $d = \dim R/I_q(\sigma)$, and test how the zero locus of $I$ controls $K(L)$ on the two toy complexes on p. 48.
- [~] **Unit 8** `[Idea]` (§3.4.1, Lemma 3.4.1): Explain how localizing at a prime $\mathfrak{m}$ with $I_q(\sigma) \not\subseteq \mathfrak{m}$ allows diagonalizing $\epsilon_{\mathfrak{m}}$ and $\sigma_{\mathfrak{m}}$ to prove $K(L)_{\mathfrak{m}} = 0$.
- [ ] **Unit 9** `[Step]` (§3.4.1, Corollary 3.4.2): Trace the converse step showing $I_q(\sigma) \neq R \implies \exists L$ with $K(L) \neq 0$ (Nullstellensatz + choosing odd $L$ so $x_i^L - 1$ has no multiple roots).
- [ ] **Unit 10** `[Step]` (§3.4.2, Prop. 3.4.3, Lemma 3.4.4, Cor. 3.4.5): Use the scalar product $\langle v,w\rangle = \mathrm{tr}(v\bar{w})$ to verify $k = qL^D - \dim_{\mathbb{F}_2}\mathrm{im}\,\sigma_L$ and (for $q=t$) $k = \dim_{\mathbb{F}_2}\mathrm{coker}\,\epsilon_L$.
- [ ] **Unit 11** `[Result]` (§3.4.2, Lemma 3.4.6, Cor. 3.4.8, Lemma 3.4.9): Connect $N$ (maximal ideals containing $\mathfrak{b}_L + I_q(\sigma)$) to $\dim_{\mathbb{F}_2} K(L)$ and interpret the scaling bounds $L_i^d/2 \le \dim_{\mathbb{F}_2} K(L_i)$ and $\dim_{\mathbb{F}_2} K(L) \le c L^d$ (odd $L$).

### Milestone 3: Fractal Operators & Topological Charges (§3.5, pp. 54–63)
- [ ] **Unit 12** `[Limit]` (§3.5, Ex. 3.2 & Ex. 3.3): Compare $\sigma$, $\epsilon$, exactness, and isolated excitations for the 2D toric code vs. the 2D Ising model.
- [ ] **Unit 13** `[Object]` (§3.5, Def. 3.9–3.10): Define topological charges via $\tilde{P} \to \tilde{E}$ and fractal generators (zero-divisors on $\mathrm{coker}\,\epsilon$); check why $f^{2^n-1}p$ creates a bounded number of excitations over $\mathbb{F}_2$.
- [ ] **Unit 14** `[Object]` (§3.5, Prop. 3.5.1): Explain the equivalence: no fractal generator $\iff$ $\mathrm{coker}\,\epsilon$ is torsion-free $\iff$ $\exists$ free $E'$ with $P \xrightarrow{\epsilon} E \to E'$ exact.
- [ ] **Unit 15** `[Idea]` (§3.5, Theorem 3.1): Outline both directions of $\text{charges}/\text{trivial} \leftrightarrow T(\mathrm{coker}\,\epsilon)$, including why the lattice shear $\zeta_m$ is needed to converge $f^{2^n-1}$ in $\mathbb{F}_2[[x_1,\dots,x_D]]$.
- [ ] **Unit 16** `[Result]` (§3.5, Theorem 3.2 & Prop. 3.5.2–3.5.4): Explain how the recursive recipe $s_{i+1}$ separates a charge by $\ge 2^r$ with energy $\le el(r+1)$, and why $d = D-2$ forces a fractal generator.

---

## Upcoming Chapters (Will Be Sliced Into 1-Minute Units As We Reach Them)
- **Chapter 4 (§4.1–§4.4):** Structure of exact Hamiltonians in 1D (Ising classification), 2D (string-mobile charges), and 3D (unavoidable point-like charges; constant degeneracy $\implies$ strings).
- **Chapter 5 (§5.1–§5.5):** No-strings rule, search for models, the 3D cubic code, degeneracy $k(L)$, bifurcating real-space RG, thermal partition function.
- **Chapter 6 (§6.1–§6.2):** Error-path RG $\implies$ $\Omega(\log L)$ energy barrier and superlinear code distance $\Omega(L^\gamma)$.
- **Chapter 7 (§7.1–§7.6):** RG decoder, Gröbner/broom algorithm, and error threshold theorem.
- **Chapter 8 (§8.1–§8.7):** Davies thermal dynamics, correctability below logarithmic barrier, and $T_{\mathrm{mem}} \ge e^{cc'\beta^2}$ lower bound.
