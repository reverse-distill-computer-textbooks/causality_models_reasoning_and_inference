# Lab: Association, adjustment, and intervention

Three independent exogenous draws are uniform on {0,1,2,3}. Their thresholds generate a binary workload class Z, a binary scheduler setting X, and a binary deadline success outcome Y. The assumed graph has arrows Z → X, Z → Y, and X → Y.

The observational procedure counts all 64 worlds, then compares the raw conditional with a weighted average of within-workload conditionals. Adjustment uses the marginal workload mix, not the workload mix among machines already using that setting. The independent oracle instead replaces the setting equation by a constant and enumerates 16 worlds. Both paths use exact integer arithmetic until printing.

```sh
python3 labs/backdoor.py
python3 labs/backdoor.py --test
rustc --edition=2021 -D warnings labs/backdoor.rs -o /tmp/backdoor
/tmp/backdoor
/tmp/backdoor --test
```

The grid compares both settings on all 16,875 models with positive workload and treatment support. A separate case drops treated support for one workload stratum: the structural oracle still computes its answer because it knows the otherwise unobserved outcome mechanism; the adjustment routine correctly declines to infer it from observational counts. This verifies the identity in a finite model class, not the causal assumptions of any real deployment.
