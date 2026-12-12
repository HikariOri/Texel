# 群与子群

本节演示公理（`axiom`）、定义（`definition`）、引理（`lemma`）、定理（`theorem`）、推论（`corollary`）、命题（`proposition`）、猜想（`conjecture`）、反例（`counterexample`）、习题（`exercise`）以及全部显式关系属性（`depends-on`、`derives-from`、`generalizes`、`specializes`、`contradicts`、`related-to`），点击右上角「**图谱**」可直观查看它们构成的彩色语义关系网络。

::: axiom {#ax-group-assoc title="群运算结合律"}
群中二元运算 $\cdot$ 对任意 $a, b, c \in G$ 满足 $\left(a \cdot b\right) \cdot c = a \cdot \left(b \cdot c\right)$。
:::

::: definition {#def-group title="群" depends-on="ax-group-assoc"}
集合 $G$ 与运算 $\cdot$ 满足封闭性、结合律、存在单位元与逆元。
:::

::: definition {#def-subgroup title="子群" depends-on="def-group"}
称 $H \leq G$，若 $H$ 在 $G$ 的运算下仍构成群。
:::

::: lemma {#lem-subgroup-test title="子群判别法" depends-on="def-subgroup"}
非空子集 $H \subseteq G$ 为子群当且仅当对任意 $a, b \in H$ 有 $ab^{-1} \in H$。
:::

::: theorem {#thm-lagrange title="拉格朗日定理" depends-on="lem-subgroup-test"}
有限群 $G$ 的子群 $H$ 满足 $\left\lvert H \right\rvert \mid \left\lvert G \right\rvert$。
:::

::: corollary {#cor-prime-order title="素数阶群" derives-from="thm-lagrange" specializes="thm-lagrange"}
素数阶群必为循环群。
:::

::: conjecture {#conj-all-abelian title="所有有限群是否皆交换"}
任意有限群均为交换群（该猜想不成立，见反例 @cex-abelian）。
:::

::: counterexample {#cex-abelian title="并非所有群交换" contradicts="conj-all-abelian" related-to="def-group"}
三阶对称群 $S_3$ 不是交换群。
:::

::: exercise {#exr-order title="元素阶的整除性" related-to="thm-lagrange"}
证明：有限群中任意元素的阶整除群的阶。
:::

::: proposition {#prop-abelian-sub title="交换性与子群" generalizes="cor-prime-order"}
交换群的任意子群仍为交换群。
:::

更多代数内容参考 [@lang2002; @rudin1976]。
