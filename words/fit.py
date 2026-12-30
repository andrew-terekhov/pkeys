#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
"""fit.py FEATURES...: the weights in src/swipe.rs, from what examples/score.rs wrote about swipes whose word is known.

The chance of a word is taken as exp(-cost) against that of the others looked at, and the weights are those that make
the right words likeliest. Run it with: uv run --no-project --with numpy --with scipy python fit.py ...
"""
import sys
import numpy as np
from scipy.optimize import minimize

X, right, group, n = [], [], [], 0
for f in sys.argv[1:]:
    for block in open(f).read().split("#\n"):
        rows = np.array([l.split() for l in block.splitlines()], dtype=np.float32)
        if len(rows) and rows[:, 0].any():
            X.append(rows[:, 1:]); right.append(rows[:, 0] > 0); group.append(np.full(len(rows), n)); n += 1
X, right, group = np.concatenate(X), np.concatenate(right), np.concatenate(group)
starts = np.flatnonzero(np.r_[True, group[1:] != group[:-1]])


def loss(w):
    s = -X @ w
    s -= np.maximum.reduceat(s, starts)[group]
    e = np.exp(s)
    all, good = np.add.reduceat(e, starts), np.add.reduceat(e * right, starts) + 1e-30
    p = e / all[group]
    q = e * right / good[group]
    return -np.log(good / all).sum() / n + 1e-4 * w @ w, X.T @ (q - p) / n + 2e-4 * w


best = minimize(loss, np.ones(X.shape[1]), jac=True, method="L-BFGS-B", bounds=[(0, None)] * X.shape[1])
s = -X @ best.x
top = np.maximum.reduceat(s, starts)
print(n, "swipes, loss", round(best.fun, 4), "first", round(100 * np.mean(np.maximum.reduceat(np.where(right, s, -1e9), starts) >= top), 2))
print("[" + ", ".join(f"{w:.3f}" for w in best.x) + "]")
