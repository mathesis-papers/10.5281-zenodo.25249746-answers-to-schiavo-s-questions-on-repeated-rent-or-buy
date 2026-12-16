# Answers to Schiavo’s questions on repeated rent-or-buy

Haobo Ma and Wenlin Zhang, 15 December 2026, revision 2. CC BY 4.0.

## Build

Run `tectonic note.tex` with Tectonic 0.17.0, or run `pdflatex note.tex` twice in this directory. The references are in the file. The three links in the formal scope paragraph lead to the Lean statements proving Theorem 1. Its sharpness example, Theorems 2 and 5, and Corollaries 3, 4 and 6 have written proofs.

## Optional finite checks

Use Rust 2021 with the standard library.

```
rustc --edition=2021 -O -C overflow-checks=yes check.rs -o check
./check
```

The program computes the minimum over all partitions into reset intervals by dynamic programming. For a final interval starting at visible increment i and ending at j, every increment at position t in that interval contributes (j-t+1) times its size. Add K for a reset just before the interval unless it is the first one. The first and final calls need no reset in an optimal schedule. All costs and comparisons use integer arithmetic.

The first enumeration covers 0 through 7 increments in {0,1,2,3,6,7} at each K in {1,3,6,10}. It checks both bounds for the guarded rule and the per-run theorem for the drop-aware rule, including equality of the two classical rules on nondecreasing inputs. It also checks the drop-aware bound under the alternative billing convention against a separate dynamic program: `dp[j]` minimizes the cost with a reset at visible call j; a last interval without a reset supplies the terminal candidates.

The second enumeration covers 1 through 6 pairs, each either (q,a)=(0,0) or q in {1,2,3} and integer a from q through 2q, at each K in {3,6,10,20}. It checks the approximate bound at the largest positive a/q, or stretch 1 for an all-zero sequence, by cross multiplication. It also checks the stronger PK bound when q is nondecreasing. The final enumeration checks the decreasing sharpness cost identities for P=1,...,8 and m in {2,3,4,8,16,32,64,128}, scaling K so that every increment is integral.

Expected output

```
Exact sessions with price 1343692, including at most two runs 2692
Approximate pairs with price 4444440
Approximate nondecreasing baselines with price 176004
Decreasing sharpness families 64
```

The enumerations test finite cases. The proofs in the note apply to arbitrary real inputs under their stated hypotheses.
