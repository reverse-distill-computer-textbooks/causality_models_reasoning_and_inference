# Start here

Causal questions ask more than what tends to occur together. If you change a setting on a processor, will latency change? Would this particular job have missed its deadline under the old setting? The first asks about a policy; the second asks about a different outcome for the same job. Neither is answered merely by predicting latency from a trace.

![A pre-existing condition influences both setting and outcome, creating a noncausal association as well as a possible direct effect.](../assets/backdoor.svg)

## Backdoor adjustment lab

The finite model has a baseline variable Z, a binary choice X, and a binary outcome Y. The observational distribution averages over different baseline mixes for X=0 and X=1. Adjustment instead averages both outcome rates over the **same** baseline distribution. The simulator checks that recipe independently by fixing X and enumerating exogenous inputs.

The default synthetic data give observational rates 0.1875 and 0.8125, but interventional rates 0.375 and 0.625. The arithmetic is exact, not a claim about any real system. Adjustment needs relevant confounders measured, the graph assumed in the lab, and support for each choice in every baseline stratum with positive mass.

[Python implementation](../labs/backdoor.py) · [Rust implementation](../labs/backdoor.rs) · [Lab instructions](../labs/README.md)

## A reading path

Start with chapters 1–3 to distinguish graph structure, observational laws and interventions. Use chapters 4–6 to separate policy, mediation and adjustment. Chapters 7–10 hold the background factors fixed when evaluating hypothetical changes, ask what the data can bound, and separate population effects from explanations of individual events.

[Cambridge table of contents](https://assets.cambridge.org/97805217/73621/toc/9780521773621_toc.pdf) · [Author’s edition outline](https://bayes.cs.ucla.edu/BOOK-2K/book-toc.html)
