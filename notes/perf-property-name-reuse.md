# Reuse constituent names in combined properties (2026-11-27)

`create_union_or_intersection_property` now uses `single_prop.name()` when its text equals the requested name,
falling back to `alloc_str(name)` otherwise. Both are arena-lived strings, as in the existing property-cache key
reuse. The combined symbol, declarations, constituent resolution, type normalization and cache writes remain
unchanged. This does not intern names or equate distinct symbols with the same name.

## Correctness

Verified TypeScript source pin `3e9236361fa97a9e6c685f4833ac457ae2d8c50a`.
Dev build, all-targets Clippy, formatting, source lint, 21 checker integration tests and 86 regression projects pass.
Full 15,448-variant conformance in eager and fast modes with all baseline categories has no diagnostic/type/symbol/
emit/map mismatches. Three cases still time out at 20 seconds: crossProductUnionIntersectionRepeatedPropDeclarationsNoOOM1,
intersectionConstructorReductionCrash, templateLiteralTypeExcessiveLength. All previously passing names remain passing;
hugeDeclarationOutputGetsTruncatedWithError, previously timed out, completed here. This is not a fully green suite.
Go Fourslash: 4,149 exercised groups pass, 413 skip; all 4,638 individual recorded outcomes match the unmodified baseline.
Production LSP diagnostic/hover/completion edit/revert probe: all 53 requests/observations match baseline.

## Measurements

Apple M4 Pro, 12 available cores, 48 GiB RAM. Baseline b76ec4fc versus this one-line change. Both use release fat LTO,
one codegen unit, full debug information, stripping disabled, no PGO/BOLT. Fast preset enabled; experimental compiler
variables cleared. Ten alternating AB/BA pairs per configuration, with one warmup before every timed invocation.
Values are medians of per-pair percentage changes; negative is lower. Hyperfine 2.0.0 hardware counters and RSS.

| Pinned workload | Configuration | Instructions | Peak RSS | Wall time |
| --- | --- | ---: | ---: | ---: |
| MUI docs 6780195595c1 | single | -0.243% | -0.444% (10/10 lower) | -0.870% |
| MUI docs 6780195595c1 | default | -0.053% | -1.261% (10/10 lower) | +0.024% |
| Compiler-Unions suite 41f652ab2df5 | single | -0.032% | -0.027% (6/10 lower) | +0.594% |
| Compiler-Unions suite 41f652ab2df5 | default | +0.009% | -0.432% (8/10 lower) | +0.483% |

Compiler-Unions retains identical existing diagnostics and exit 2; measured exits must match preflight.
Initial MUI batch with only one preflight warmup per binary also reduced RSS (9/10 single, 8/10 default), but its
instruction results tracked AB/BA order and default wall time was +0.98%. The per-invocation-warmup repeat reduces
that concern. Instruction/time spreads remain larger than the small medians; no established CPU or wall-clock
speedup claim. Retain for repeatable MUI memory reduction. Only two catalog workloads measured, not the full catalog.
Raw measurements, binary hashes, source patch and logs: `target/resolution-audit/name-reuse/`.

## Matching names: existing design and next evidence

`NameCounts` already discards names occurring in only one constituent from never-reduction, using a pooled ordered
open-addressing table. `SymbolMap` uses hash fingerprints, pointer equality and short-text comparison; `HashedName`
is a reusable hash, not an interned ID. Symbol/type IDs do not identify textual names. Full identifier interning
previously cost +9% parse time (`mem-round2.md`, summarized in `perf-round2-followups.md`); generic property fast paths,
negative caches and count-table Bloom filters were also rejected. Before revisiting, measure hashing versus text
collision checks and repeated probes, especially on lazy/mapped members; preserve resolution order and private/
optional semantics. Reusing strings improves existing pointer-equality opportunities without a new global interner.
