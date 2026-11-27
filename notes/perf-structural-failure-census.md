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

Next: isolate the slow `renderOption` signature pair and determine why the mapped table is materialized before
rejection, whether that work is required for diagnostics/budgets, and whether a proposed change merely moves it to a
later consumer. Do not infer from the large relation interval that resolution can be skipped, or from a property's
name that all calls of that name share the same types. Raw artifacts: `target/resolution-audit/value-census/`.
