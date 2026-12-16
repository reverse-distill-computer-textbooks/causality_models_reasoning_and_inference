"""Exact back-door adjustment for a finite binary structural causal model."""
from itertools import product
import sys

D = 4


def observed(m):
    r, a, b, *y = m
    counts = [[[0, 0] for _ in range(2)] for _ in range(2)]
    for u, v, w in product(range(D), repeat=3):
        z = int(u < r)
        x = int(v < (a, b)[z])
        counts[z][x][int(w < y[2*z + x])] += 1
    return counts


def adjust(counts, x):
    n, d = 0, 1
    for row in counts:
        total = sum(map(sum, row))
        cell = sum(row[x])
        if total == 0:
            continue
        if cell == 0:
            return None
        # Combine the old accumulator and P(Z=z) P(Y=1 | Z=z,X=x).
        n, d = n*cell*D**3 + total*row[x][1]*d, d*cell*D**3
    return n, d


def intervene(m, x):
    # Replace the X equation. The treatment noise can be omitted entirely.
    r, _, _, *y = m
    hits = 0
    for u, w in product(range(D), repeat=2):
        z = int(u < r)
        hits += int(w < y[2*z + x])
    return hits, D**2


def naive(counts, x):
    return sum(row[x][1] for row in counts), sum(sum(row[x]) for row in counts)


def test():
    checked = 0
    for r, a, b in product(range(1,D), repeat=3):
        for ys in product(range(D+1), repeat=4):
            m = (r, a, b, *ys)
            table = observed(m)
            for x in (0, 1):
                n, d = adjust(table, x)
                p, q = intervene(m, x)
                assert n*q == p*d
                checked += 1
    m = (2, 0, 3, 0, 1, 3, 4)
    assert adjust(observed(m), 1) is None
    assert intervene(m, 1) == (10, 16)
    print(f"{checked} exact comparisons passed; positivity failure detected")


def demo():
    m = (2, 1, 3, 0, 1, 3, 4)
    for x in (0, 1):
        a, b = naive(observed(m), x)
        c, d = adjust(observed(m), x)
        e, f = intervene(m, x)
        print(f"x={x}: observed={a/b:.6f}, adjusted={c/d:.6f}, do={e/f:.6f}")


if __name__ == "__main__":
    (test if "--test" in sys.argv else demo)()
