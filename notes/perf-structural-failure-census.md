# Structural rejection census (2026-11-27)

User requested a failure-reason census instead of further name micro-optimizations. This branch extends the existing
`work-census` feature; it is instrumentation, not a shipping optimization. Baseline: 9a80cddb. Benchmark runner,
catalog and workload inputs are unchanged. See `docs/DEBUGGING.md` for building and report interpretation.

## Measurement validity

The old census's late-success discriminant-index experiment called `get_properties_of_type`, `get_type_of_symbol`
and extra relations after a successful constituent check. On pinned MUI it added exactly 36,072 types and 44,438
instantiations in both checker modes, plus 12,132 symbols in fast mode and 9,329 eager. Those initial results were
rejected. The speculative probes now require `TSRS_WORK_CENSUS_INDEX_PROBES=1`; late-success indexability is not
collected without them. The ordinary compiler path is unchanged.

Three final enabled/disabled alternating pairs per eager/fast configuration have identical Files, Identifiers,
Symbols, Types and Instantiations, successful exits and empty diagnostics. Final fast counts: 2,455,374 symbols,
793,130 types, 2,661,874 instantiations. Eager: 2,903,006 symbols, 805,041 types, 2,708,793 instantiations.
This counter check is not a proof of every cache's equality. Diagnostic-bearing regression checks also matter.

Apple M4 Pro, 12 cores, 48 GiB. Symbol-bearing release, fat LTO, one codegen unit, no stripping, no PGO/BOLT.
MUI docs pin 6780195595c12252a130aa5ae5c5bd461229c6b7, `-p docs --noEmit --incremental false --pretty false
--singleThreaded --extendedDiagnostics`. Experimental variables cleaned; fast or eager explicit. Instrumentation
adds roughly 8-11% wall time in these runs; these are census timings, not an uninstrumented speedup measurement.
Final runs were sequential and did not overlap this investigation's builds or conformance runs.

## Findings

Counts include nested calls. Times below are medians over three runs and include only the outermost call of the
named phase, partitioned by its terminal result; thus property failure rows do not double-count each other.
Property and signature phase times can overlap each other and must not be added.

| Terminal outcome | Fast calls (all / outer) | Fast outer ms | Eager outer ms |
| --- | ---: | ---: | ---: |
| Missing required property | 63,784 / 44,790 | 18.126 | 16.200 |
| Union-valued property incompatibility | 10,145 / 6,603 | 176.211 | 200.978 |
| Other structured property incompatibility | 2,049 / 1,235 | 2.832 | 2.678 |
| Signature incompatibility | 9,209 / 6,081 | 43.085 | 54.534 |

All failed outer property calls total 208.628 ms fast, 230.120 ms eager. Union-valued incompatibilities account for
84.46% / 87.33% of that time, but only 7.38% of all fast property failures. About 69% of union-valued failures occur
on the first attempted non-identity property comparison. Missing names cause 271,091 required-name probes and no
recursive property comparisons, but comparatively little measured time. Simple primitive/literal property failures
are cheaper still (2,908 calls; 0.615 ms fast outer).

Union-valued means either already-resolved effective property type has the Union flag; it does not mean the target
object itself is a union, nor that all elapsed time is constituent matching. These calls include nested inference,
member resolution, normalization and successful/failed relations. Their all-depth inclusive time is 871 ms fast,
but summing that would double-count nested calls; 176 ms is the non-overlapping outer-phase number.

Identity-property comparisons are recorded as `other` and do not increment the new property-comparison counter.
A zero comparison count therefore does not imply no member walking. Signature counters currently distinguish only
success/failure, not parameter/return/arity subreasons. Effective-type classification reads flags already obtained by
the original path; it introduces no type-resolution query. The initial capture did not attribute failures to names;
the follow-up below adds that attribution.

## Next target, not a proven optimization

Inspect the expensive first-field union-valued failures, separating constituent relation work from mandatory
instantiation/resolution. A missing-name fingerprint is not supported as the primary target by this workload.
Do not repeat the rejected generic discriminant-index/prefilter experiments without new evidence: skipped relations
can change TS2589/TS2859 budget boundaries, resolution diagnostics and caches (`perf-checker-algorithms.md`).

## Validation and artifacts

Dev build, all-targets Clippy with the feature, formatting/source checks, 21 checker integration tests and all 86
regressions with the census active passed. Full 15,448-variant eager/fast conformance with every baseline category
has no mismatches; three known baseline cases time out. No baseline passes lost. Final fast suite was rerun after
the speculative-probe gate and outer timing changes. A bounded read-only subagent audit timed out, not approval.
Raw binary hash, commands, counters, reports, analysis scripts and logs: `target/resolution-audit/failure-census/`.

## Property-value stage follow-up (2026-11-27)

Three new alternating enabled/disabled pairs per mode retain exactly the same semantic counters and empty diagnostics.
The report records only type aliases/symbols and flags already available after the original retrieval/comparison;
it does not stringify full types or ask for an additional resolution. Wildcard targets still return without retrieving
the source type. Full eager/fast all-baseline conformance loses no prior passes; three known timeouts remain. Dev build,
all-target Clippy, 21 checker tests, 86 census-active regressions, formatting and source lint pass.

These new stage clocks are raw instrumented time, not the calibrated phase timings above. Outer counts/times exclude
nested calls to `isPropertySymbolTypeRelated`, not nested calls to `propertiesRelatedTo`; the scopes differ. Some value
checks occur outside the ordinary property loop, so failed-union counts are 10,217 here rather than 10,145 above.
Instrumentation on/off median wall times: fast 3.189 / 2.724 s, eager 3.446 / 2.891 s (roughly 17% / 19% overhead).
No before/after performance benefit is claimed. Builds and conformance did not overlap these final measurements.

For 6,600 outer failed union-valued checks, direct target retrieval costs 0.678 ms fast, source retrieval 0.309 ms,
and the subsequent relation interval 183.515 ms. Eager confirms 0.686 / 0.295 / 205.424 ms respectively.
A relation interval still includes mandatory resolution/instantiation performed by its callees.

| Property | Failed value calls (all / outer) | Fast outer relation ms | Eager outer relation ms |
| --- | ---: | ---: | ---: |
| renderOption | 10 / 7 | 129.504 | 137.407 |
| styleOverrides | 359 / 358 | 23.378 | 38.680 |
| sx | 145 / 143 | 10.071 | 10.448 |
| ref | 3,733 / 2,156 | 6.359 | 6.431 |

`renderOption` accounts for 70.6% of fast outer failed-union relation time, not 70.6% of program time. Within its
relation interval, category-outer mapped-member resolution takes a median 90.697 ms fast / 94.252 ms eager. Signature
and structural-relation spans also include that work, so their times must not be added to it. Direct retrieval of
`renderOption`'s value types takes only about 0.004 ms combined. Its anonymous union-to-union calls incur 102,400
instantiations / 25,625 new types across all relation depths in fast mode, versus 18 / 16 during direct retrieval.
Those all-depth counters overlap nested calls and are not a global budget reduction opportunity.

MUI's `Autocomplete.d.ts:361` declares `renderOption` as a callback-or-undefined. Its fourth parameter is generic
`AutocompleteOwnerState`, which includes `AutocompleteProps` again via an intersection (`Autocomplete.d.ts:37`).
This identifies a concrete recursive signature shape to investigate, but the report's anonymous union labels do not
identify the exact generic instantiation or the parameter that ultimately fails. The mapped `Partial` work seen in
the overall census is not yet attributed to one particular type instance inside this comparison.

The follow-up below isolates this pair and tests moving its materialization. Do not infer from the large relation
interval that resolution can be skipped, or from a property's name that all calls of that name share the same types.
Raw artifacts: `target/resolution-audit/value-census/`.

## renderOption isolation and demand experiment (2026-11-27)

The slow failures are **internal variance probes**, not rejected application callback assignments. The active
variance root is `AutocompleteProps<Value, Multiple, DisableClearable, FreeSolo, ChipComponent>`. The failing callback
parameter is `ownerState`, index 3. Its `AutocompleteOwnerState` argument vector contains synthetic subtype/supertype
markers in place of a formal generic parameter; the other arguments remain formal parameters, not a user's concrete
instantiation. The captured slow pair varies `DisableClearable` in both directions. Failure logs also show `Multiple`,
`FreeSolo` and `ChipComponent` probes at this parameter. A printed `?` is a marker, not an application type argument.
Type-printing dumps are non-observational and were not used for timings. All temporary checker hooks were restored.

A three-line entry point importing the unchanged pinned MUI sources preserves the hotspot:

```ts
import type { AutocompleteProps } from "@mui/material/Autocomplete";
declare const source: AutocompleteProps<string, false, false, false>;
const target: AutocompleteProps<string, false, true, false> = source;
```

Use a scratch tsconfig extending `bench/.work/solutions/mui-docs/tsconfig.json`, with `files: ["a.ts"]`, `include: []`,
`skipLibCheck: true`, `incremental: false`, `types: ["node", "react"]`, and an absolute `typeRoots` pointing to that
workload's `node_modules/@types`. Inherited workspace `paths` are essential: a standalone import without them gives
missing-module errors and is not a valid reproduction. MUI remains pinned at `6780195595c12252a130aa5ae5c5bd461229c6b7`.
This reduces the program from 16,766 files to 856, not to a dependency-free three-line program. Go and Rust agree on
TS2322, its location, full message chain and exit 2. The application assignment fails on `value`; the internal slow
variance probe fails on `ownerState`. These are different comparisons.

The reproduction disproves the assumption of one huge mapped table behind this hotspot. Fast mode resolves **860
`Partial` tables**, each in the 257..512-key bucket, with 291,581 keys total; eager resolves 922 tables / 321,262 keys.
A temporary fast-mode metadata-only dump classifies 831 as
`Partial<ComponentPropsWithRef<...>>` under the `AutocompleteProps` variance stack. There are 853 distinct outer
argument type IDs across the 860 resolutions. The 831 component-prop arguments expose 475 distinct existing alias
input-ID vectors. Repeated input vectors are a lead, not proof of redundant work: conditional context, alias wrappers
and captured mappers still need inspection. Do not merge types based on alias/name labels or this histogram alone.

To test whether warming removes work, compare two scratch programs using aliases `A`/`B` for the types above. The
warm program adds `type Warm = A extends B ? true : false; const warm: Warm = false;` before the same assignment.
Three census-enabled runs per mode/program show the hotspot moving into `Warm` (about 126 ms attributed to its alias
in one fast run), with the same 10 failed value calls / seven outer calls. Cold/warm mapped totals also match within
each mode: 860 tables / 291,581 keys fast and 922 / 321,262 eager.
Global Types/Instantiations are exactly unchanged between cold and warm:

| Mode | Cold and warm Types | Cold and warm Instantiations |
| --- | ---: | ---: |
| Fast | 100,624 | 572,039 |
| Eager | 103,722 | 585,511 |

Identifiers/symbols differ because the warm input declares additional names. Separately, enabled/disabled census
runs match all five semantic counters, full diagnostics and exit status within each of the four programs/modes.
These instrumented times are attribution, not a benchmark speedup; the timing batch is not a controlled AB/BA
shipping comparison. The warm experiment demonstrates relocation, not that every conceivable lazy shortcut merely
moves work or that all 860 tables are intrinsically necessary.

`testdata/regressions/recursive-owner-state-variance` preserves a dependency-free related shape: a recursive callback
owner state intersected with a mapped eight-member union over 32 keys. Its full TS2322 chain matches the clean Cargo
reference `3e9236361fa97a9e6c685f4833ac457ae2d8c50a`. It does not reproduce MUI's exact materialization mix. A scratch
32/128/512-key × 8/32-member matrix confirms scaling of this smaller shape; do not extrapolate its timings to MUI.

Restored dev build, 21 checker tests, **87 census-active regressions**, formatting/source lint and `git diff --check`
pass. Compiler sources are unchanged from e2040ce9, so its full conformance evidence remains applicable; no new full
suite or shipping optimization is claimed. Safe/unsafe branches and benchmark/catalog/workload inputs are unchanged.
Next inspect why component-prop alias inputs produce distinct mapped instances during variance, and whether a specific
cache/materialization improvement preserves resolution order, diagnostics, caches and TS2589/TS2859 boundaries.
Raw scripts, hashes, on/off counters, oracle output, timing reports and discarded dump patches:
`target/resolution-audit/render-option/`.

## Hardware cache follow-up (2026-11-27)

After the user accepted the Xcode license, Instruments CPU Counters worked through
`DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer`. The prior Hyperfine captures did not measure cache misses;
whole-process IPC alone was not sufficient to decide this question. Xcode's `RecountDT.framework` analysis definitions
provide guided `processing`, `delivery` and `metrics/l1d_metrics` modes, selected through `--recording-options` JSON.

Captured the unchanged, uninstrumented name-reuse release binary (9a80cddb), SHA256
`9ee70dd003a351dd255eac1949a6f8336a3ce52b11dc80b1aca942bb4d27be2d`, with the previously controlled full-symbol/fat-LTO
build. Same pinned MUI input, fast mode, single checker, `RAYON_NUM_THREADS=1`, and one native warmup before each trace.
Three sequential full-workload captures per mode; one small-repro sanity capture each for processing and delivery.
Modes were recorded separately, not simultaneously. Native and captured diagnostics/exits match. Separate full and
small-repro captures with extended diagnostics also match all five semantic counters against native preflights.
Full-workload counters remain Files 16,766 / Identifiers 783,844 / Symbols 2,455,374 / Types 793,130 /
Instantiations 2,661,874. No compiler, benchmark harness, catalog or workload input changes.

Metrics are exported from `MetricTable`, joined by thread to the nearest Time Profiler sample at each counter
interval's endpoint, with a 100 us maximum difference. Scope classification uses existing symbol names:
`get_diagnostics`, `get_variances_worker`, `resolve_mapped_type_members`. This is approximate statistical attribution,
not exact instrumentation of function entry/exit. All scopes are inclusive and overlap. Full-workload variance/mapped
scopes contain all matching calls, not only the measured renderOption pair. Unmatched intervals remain in whole-process
results but not in the classified scopes. The small repro provides a narrower cross-check, not a repeated benchmark.
External profiling can perturb scheduling and caches; repeatability does not remove that observer effect.

| Scope | Critical L1D miss, no execution | Critical L1D miss while executing | L1I delivery latency | L1D load misses / speculative load uops |
| --- | ---: | ---: | ---: | ---: |
| Whole process | 10.18% | 12.79% | 4.66% | 4.25% |
| Checker | 9.27% | 12.53% | 2.91% | 4.18% |
| Variance | 7.01% | 14.34% | 0.66% | 5.18% |
| Mapped members | 7.14% | 14.83% | 0.87% | 4.91% |

These are medians of time-weighted per-interval metric means (or ratios of summed speculative counts). Critical-miss
metrics are fractions in Apple's instruction-processing view: the instruction window contains work, its oldest tracked
load/store misses L1D, and either no uop executes or at least one does. The overlap column is **not additional fully
stalled time**. L1I latency measures lost sustainable instruction bandwidth in the delivery view, **not a fraction of
runtime**. Do not add columns or interpret them as achievable speedup. Speculative load-uop ratios are not retired-
instruction MPKI, nor an exact count of architectural cache accesses. Cycle-weighted alternatives are retained in raw
analysis; checker/variance/mapped fractions differ only slightly, while startup-heavy whole-process figures differ more.

Repeated checker idle-critical-L1D means span 9.05..9.31%; mapped spans 7.05..7.50%. Checker L1I delivery latency spans
2.76..3.01%; mapped spans 0.71..0.88%. The smaller repro's mapped scope has 3.54% critical-L1D/no-execution,
10.81% overlapping execution, and 0.56% L1I delivery latency. Its checker scope is 5.20 / 10.86 / 2.22% respectively.

Cache misses are real, but these captures do not support most of the mapped-type cost being L1 eviction stalls.
Instruction-processing `executing` is about 73% for mapped work in the full workload and 82% in the smaller repro;
this means at least one uop executes, not that the code is efficient or all of that work is semantically necessary.
Instruction-delivery bandwidth loss is about 16% in checker/mapped scopes, much larger than their measured L1I latency;
its exact cause is not isolated. No L2/DRAM latency breakdown, cache-line reuse/eviction classification, exact miss-site
attribution or candidate layout optimization is claimed. Locality could still yield worthwhile improvements.

The first minimal trace caused the scratch driver to stop on xctrace exit 54 (the compiler intentionally exits 2).
That trace is retained but excluded from the final analysis; the corrected driver verifies the trace's target status
and diagnostics before accepting 54. Parser normalization handles Swift-derived tables whose XML schema is omitted.
A bounded read-only methodology audit timed out without findings or approval. Compiler sources are unchanged; no new
compiler correctness suite was necessary or run for these external captures. Source lint and diff checks pass.
Raw trace bundles, options JSON, exporter/parser/capture scripts, metric definitions, native/captured output,
metadata and summary: `target/resolution-audit/cache-locality/`.

### Physical layout and ARM64 feasibility audit (2026-11-27)

The user requested concrete compaction evidence from an embedded/compiler/assembly perspective. Inspected the
unchanged safe release executable above, its retained fat-LTO object DWARF, constructor/accessor assembly, source,
and prior dense-link/layout experiments. This is an audit, not a compiler change or measured candidate.

Native compressed-pointer layouts from DWARF:

| Record | Bytes | Observation |
| --- | ---: | --- |
| Symbol header | 16 | Four 4-byte fields; ordinary symbols add inline data |
| Ordinary SymbolWithData | 32 | Header plus 16-byte name/declaration data |
| ValueSymbolLinks | 16 | Tagged second word at 0, resolved_type at 8, first at 12 |
| MappedSymbolLinks | 8 | key_type at 0, synthetic_origin at 4 |
| SymbolMap | 24 | Compact entry vector and tagged extra state |

Mapped member construction uses an ordinary symbol, value links, then mapped links. Their record bodies total
56 bytes, excluding index/control arrays, table entries, string/declaration backing, chunks and unused capacity.
These are already compressed/tagged layouts; generic field reordering supplies no obvious padding win. The
860 Partial table headers themselves total only 20,640 bytes. Census key totals are cumulative work, not a live
heap saving, and do not by themselves identify redundant declarations or interchangeable captured contexts.

Assembly confirms concrete representation bookkeeping:
- Value-link get at 0x100279380 decodes the symbol handle, reads/assigns its observable ID, routes high/ordinary
  IDs, and follows group/offset/chunk indexes. Compressed handles become addresses via base plus handle shifted
  by three; they are not ordinary 64-bit pointers hidden behind a Rust abstraction.
- new_mapped_type_member at 0x1002884c0 calls this accessor, then runs tagged-mode checks for containing_type and
  name_type. A specialized fresh-record initializer might simplify those checks; the current compiler cannot
  assume a general store accessor returns a freshly defaulted record.
- At 0x100288868 onward it separately hashes the new symbol handle (multiply/rotate), compares eight control
  bytes using NEON, probes keys and follows a chunk index to store the two mapped-link handles. This is actual
  executed indexing work, not a claim that cache misses dominate. LTO folds identical generic helper bodies;
  the disassembler's AssertionLinks create label is not the semantic type of this call.

One physically plausible candidate already exists, unbuilt: E in notes/mem-dense-link-tables.md addresses
mapped records through value-symbol ID groups instead of a separate pointer-key hash. Preserve stable record
chunks and the existing ID-assignment event/order; reuse an index, not semantic results or symbol identities.
An 8-byte mapped payload currently also needs an 8-byte hash slot before control bytes and spare capacity.
Whether a grouped offset array is smaller depends on measured mapped-subset occupancy. Earlier modeled savings
vary sharply by workload, and were not measured on MUI.

The three creation sites (mapped factory and two spread-property paths in checker_07.rs) create value links before
mapped links. Other has/read consumers, ordinary/high IDs, overflow, and frozen-parent copy-on-first-access still
need preservation. MappedSymbolLinks also holds spread origins; it is not confined to CheckFlags::Mapped.
The bounded reviewer found implementable bookkeeping requirements, not proof of correctness or benefit.

The existing three full L1D traces contain 8,140 Time Profiler samples, 905 with mapped resolution and 121 with
new_mapped_type_member beneath it: about 13.4% of mapped samples and 1.49% of all process samples. These are
inclusive counts, include modifier lookup/descendants, overlap other scopes, and are not exact runtime fractions
or a hard speedup bound. Nevertheless they caution against treating constructor/index tuning as an explanation
for most mapped cost. No broad compaction, shared-metadata scheme, or CPU optimization is selected.

Evidence: target/resolution-audit/compact-layout/ contains record DWARF, native assembly, symbol inventory and
samples.mjs/samples.json; dwarf data comes from the retained object in the executable's debug map, not an empty
standalone Mach-O DWARF query. Compiler and benchmark sources are unchanged; only source lint/diff checks are
needed for this documentation-only follow-up.
