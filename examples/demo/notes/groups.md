# 群与子群

本节演示：公理、引理、推论、反例、习题以及多种关系（`derives-from`、`generalizes`、`related-to`）。

::: definition {#def-group title="群"}
集合 $G$ 与运算 $\cdot$ 满足封闭性、结合律、存在单位元与逆元。
:::

::: definition {#def-subgroup title="子群" depends-on="def-group"}
称 $H \leq G$，若 $H$ 在 $G$ 的运算下仍构成群。
:::

::: lemma {#lem-subgroup-test title="子群判别法" depends-on="def-subgroup"}
非空子集 $H \subseteq G$ 为子群当且仅当 $a, b \in H \Rightarrow ab^{-1} \in H$。
:::

::: theorem {#thm-lagrange title="拉格朗日定理" depends-on="lem-subgroup-test"}
有限群 $G$ 的子群 $H$ 满足 $\left\lvert H \right\rvert \mid \left\lvert G \right\rvert$。
:::

::: corollary {#cor-prime-order title="素数阶群" derives-from="thm-lagrange"}
素数阶群是循环群。
:::

::: counterexample {#cex-abelian title="并非所有群交换" related-to="def-group"}
对称群 $S_3$ 不是交换群。
:::

::: exercise {#exr-order title="练习" related-to="thm-lagrange"}
证明：群中元素的阶整除群的阶。
:::

::: proposition {#prop-abelian-sub title="交换性与子群" generalizes="cex-abelian"}
交换群的任意子群仍为交换群。
:::

参考 [@lang2002; @rudin1976]。
