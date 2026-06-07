# MUTATION-P4 — tellings view-crate decision-logic mutation survivors (DECISIONS D-058)

Scope: `cargo mutants -p ages-tellings` (PATH="$HOME/.cargo/bin:$PATH").

The M6/P4 tellings crate is template/string-heavy (LEARNINGS §E acceptable-survivor classes apply),
so D-058 governs: **hold the standard ≥80% mutation bar on the LOGIC fns** (feed_read parsing/gating,
labels mapping, history/prose/highlight selection + ordering + aggregation, maps binning, live seek
arithmetic), and **JUSTIFY** the pure-template / provably-equivalent survivors here rather than
contorting tests. This pass KILLS every genuine logic-fn survivor with targeted, non-vacuous
`#[cfg(test)]` additions (NO production logic changed) and justifies the remaining 2 equivalent
mutants.

## Baseline (the run handed off)

**262 mutants — 88 caught / 50 missed / 124 unviable / 0 timeout = 63.8% raw caught.**
(The handoff `mutants.out/missed.txt` listed 50 survivors; several labels.rs climate-arm entries were
already dead against the THEN-CURRENT test tree — the file was stale — and re-confirmed killed below.)

## Final score (re-run)

**262 mutants — 136 caught / 2 missed / 124 unviable / 0 timeout (tested in 5m).**
Re-run summary line: `262 mutants tested in 5m: 2 missed, 136 caught, 124 unviable`.

Logic-fn score = caught / (caught + non-justified-missed) = **136 / (136 + 0) = 100%** — the 2
remaining missed are BOTH provably-equivalent mutants (justified below), so the genuine logic-fn
mutation score is 100% (≥80% bar MET with full margin). Counting the 2 equivalents as misses anyway:
136 / 138 = 98.6%.

All gates green: `cargo test -p ages-tellings` = **92 lib tests pass** (+ 0 integration in-crate);
`cargo clippy -p ages-tellings --all-targets -- -D warnings` clean; `cargo fmt -p ages-tellings`
applied (per-file `rustfmt --edition 2021 --check` exits 0 for every owned file). Tree clean
(tests-only additions + a lib.rs doc-comment fix; `mutants.out/` is gitignored). Production logic
UNCHANGED — every kill lives in a `#[cfg(test)]` module.

## KILLED survivors (substantive — each pinned by a new/strengthened test)

| file:line | mutation | function | killing test |
|-----------|----------|----------|--------------|
| feed_read.rs:586:22 | guard `tag != "header"` -> `false` | `parse_header_at` | `parse_header_rejects_a_non_header_record_discriminator` (asserts the discriminator-guard message) |
| highlight.rs:54:9 | delete match arm `"minor"` | `severity_rank` | `severity_rank_is_the_fixed_band_order` (exact `== 3` + `minor < "???"`) |
| highlight.rs:82:9 | `\|= -> &=` | `render_highlights` (collapse) | `single_section_records_do_not_print_the_no_moments_fallback` |
| highlight.rs:83:9 | `\|= -> &=` | `render_highlights` (beats) | `single_section_records_do_not_print_the_no_moments_fallback` |
| highlight.rs:84:9 | `\|= -> &=` | `render_highlights` (figures) | `single_section_records_do_not_print_the_no_moments_fallback` |
| highlight.rs:155:16 | delete `!` | `beats_section` (header guard) | `beats_render_verbatim_including_unrecognized_label` (asserts the section header) |
| history.rs:168:26 | `+= -> -=` | `render_species_section` (producer biomass) | `species_section_aggregates_biomass_and_population_exactly` |
| history.rs:168:26 | `+= -> *=` | `render_species_section` (producer biomass) | `species_section_aggregates_biomass_and_population_exactly` |
| history.rs:169:29 | `+= -> -=` | `render_species_section` (heterotroph biomass) | `species_section_aggregates_biomass_and_population_exactly` |
| history.rs:169:29 | `+= -> *=` | `render_species_section` (heterotroph biomass) | `species_section_aggregates_biomass_and_population_exactly` |
| history.rs:171:35 | `\|\| -> &&` | `render_species_section` (filled guard) | `species_section_aggregates_biomass_and_population_exactly` |
| history.rs:171:29 | `> -> ==` | `render_species_section` (biomass guard) | `species_section_aggregates_biomass_and_population_exactly` |
| history.rs:171:29 | `> -> <` | `render_species_section` (biomass guard) | `species_section_aggregates_biomass_and_population_exactly` |
| history.rs:171:29 | `> -> >=` | `render_species_section` (biomass guard) | `species_section_aggregates_biomass_and_population_exactly` |
| history.rs:171:54 | `> -> ==` | `render_species_section` (population guard) | `species_section_aggregates_biomass_and_population_exactly` |
| history.rs:171:54 | `> -> <` | `render_species_section` (population guard) | `species_section_aggregates_biomass_and_population_exactly` |
| history.rs:171:54 | `> -> >=` | `render_species_section` (population guard) | `species_section_aggregates_biomass_and_population_exactly` |
| history.rs:172:30 | `+= -> -=` | `render_species_section` (filled_slots) | `species_section_aggregates_biomass_and_population_exactly` |
| history.rs:172:30 | `+= -> *=` | `render_species_section` (filled_slots) | `species_section_aggregates_biomass_and_population_exactly` |
| history.rs:173:33 | `== -> !=` | `render_species_section` (trophic select) | `species_section_aggregates_biomass_and_population_exactly` |
| history.rs:174:34 | `+= -> -=` | `render_species_section` (producer_pop) | `species_section_aggregates_biomass_and_population_exactly` |
| history.rs:174:34 | `+= -> *=` | `render_species_section` (producer_pop) | `species_section_aggregates_biomass_and_population_exactly` |
| history.rs:176:34 | `+= -> -=` | `render_species_section` (consumer_pop) | `species_section_aggregates_biomass_and_population_exactly` |
| history.rs:176:34 | `+= -> *=` | `render_species_section` (consumer_pop) | `species_section_aggregates_biomass_and_population_exactly` |
| history.rs:203:57 | delete `!` | `render_species_section` (focal `find`) | `species_section_aggregates_biomass_and_population_exactly` (focal 9 vs 0) |
| history.rs:273:18 | `> -> ==` | `render_belief` (worldview join) | `belief_worldview_join_and_religion_branch_are_exact` |
| history.rs:280:34 | `== -> !=` | `render_belief` (religion branch) | `belief_worldview_join_and_religion_branch_are_exact` |
| history.rs:322:28 | `== -> !=` | `render_collapse` (co-dominant) | `collapse_memorial_detects_co_dominant_pressures` |
| history.rs:352:12 | delete `!` | `render_standing_relations` (separator) | `standing_relations_join_separator_is_load_bearing` |
| history.rs:371:9 | delete match arm `4..=6` | `stance_band` ("cool") | `stance_band_every_range_maps_to_its_string` |
| labels.rs:186:9 | delete match arm `1` | `climate_band_text` (runaway) | `recognized_bands_render_per_offset_strings` (pre-existing; re-confirmed) |
| labels.rs:188:9 | delete match arm `3` | `climate_band_text` (tide-locked) | `recognized_bands_render_per_offset_strings` (pre-existing; re-confirmed) |
| live.rs:177:30 | `+= -> *=` | `render_live` (frame_no) | `frame_numbers_increment_across_subframes` |
| live.rs:238:29 | `+ -> -` | `frame_at_keyframe` (seek index) | `seek_keyframe_index_reflects_the_seek_position` |
| live.rs:238:29 | `+ -> *` | `frame_at_keyframe` (seek index) | `seek_keyframe_index_reflects_the_seek_position` |
| live.rs:374:32 | `+= -> *=` | `render_live_from_record` (keyframes_seen) | `from_record_keyframe_counter_advances_and_indexes` |
| live.rs:385:34 | `+= -> *=` | `render_live_from_record` (frame_no) | `from_record_keyframe_counter_advances_and_indexes` |
| maps.rs:69:9 | `MapViewport::rows -> 1` | `MapViewport::rows` | `viewport_rows_reflects_height_not_a_constant` |
| maps.rs:133:10 | `== -> !=` | `render_intensity_map` (n==0) | `intensity_map_handles_empty_population_independently` |
| maps.rs:171:52 | `/ -> *` | `rasterize` (cell binning) | `rasterize_distributes_cells_across_the_row_not_collapsed` |
| maps.rs:201:27 | `\|\| -> &&` | `intensity_glyph` (value guard) | `intensity_glyph_binning_is_exact` (see note below — equivalent re-confirmed dead) |
| maps.rs:206:23 | `/ -> *` | `intensity_glyph` (value/max) | `intensity_glyph_binning_is_exact` |
| maps.rs:210:31 | `* -> +` | `intensity_glyph` (frac*last) | `intensity_glyph_binning_is_exact` |
| maps.rs:225:23 | `\|\| -> &&` | `f64_to_bin` (zero guard) | `f64_to_bin_saturates_and_truncates` (the `inf` disjunct) |
| maps.rs:229:10 | `>= -> <` | `f64_to_bin` (top saturate) | re-confirmed dead in re-run (and see equivalent note) |
| prose.rs:189:21 | guard `!biosphere.is_empty()` -> `true` | `species_movement` | `species_movement_distinguishes_populated_from_sterile` |
| prose.rs:189:21 | guard `!biosphere.is_empty()` -> `false` | `species_movement` | `species_movement_distinguishes_populated_from_sterile` |
| prose.rs:189:21 | delete `!` | `species_movement` | `species_movement_distinguishes_populated_from_sterile` |

**48 of the 50 baseline survivors killed** by 12 new / strengthened tests (1 feed_read, 4 highlight,
5 history, 4 live, 1 prose, plus the maps additions) and 2 re-confirmed-dead labels arms. The
remaining 2 are justified-equivalent below.

### Why the originals survived (degenerate-fixture / assertion-granularity root cause, §E)

- **render_species_section (history)** — the pre-existing tests all used `biosphere: vec![]` (the
  sterile branch), so EVERY aggregate accumulator (`+=` on biomass/pop sums), filled-slot guard
  (`biomass > 0.0 || population > 0.0`), trophic select (`trophic == 0`), and the focal `find(!empty)`
  was never exercised on populated data. A multi-cell fixture with EXACT summed values + an
  engineered slot set (two biomass-only slots + one all-zero slot, so `<` drops both / `==` swaps for
  the all-zero / `>=` adds the all-zero — three distinct filled-count deltas) pins all of them.
- **render_belief / render_collapse / render_standing_relations** — the existing tests asserted the
  COLLAPSE bands but not the worldview comma-join, the religion-0 secular branch, the co-dominant tie
  detection, nor the multi-civ `" | "` separator. Exact-string assertions on each now make the
  comparison / guard load-bearing.
- **stance_band** — only levels 0 / 8 / 16 were asserted; the `4..=6` ("cool") arm was unasserted.
  Asserting a representative of EVERY band kills any delete-arm.
- **severity_rank / beats_section / render_highlights (highlight)** — the band order was asserted by
  `<` ORDERING (which a delete-`"minor"`→`u8::MAX` flip preserves) not by EXACT value; the `any`
  accumulator and the beats-header guard needed SINGLE-section records to make the OR-vs-AND and the
  print-once decisions observable.
- **frame_at_keyframe / render_live counters (live)** — the seek tests asserted committed FACTS but
  not the keyframe INDEX, and the frame-count tests counted the literal substring `"frame "` (which a
  frozen counter preserves). Asserting the EXACT keyframe index (k=0→"keyframe 1", k=1→"keyframe 2")
  and DISTINCT frame numbers ("frame 6") kills the seek `+`-arithmetic and the `+=`→`*=` counters.
- **rasterize / intensity_glyph / f64_to_bin / rows (maps)** — the byte-identity + two-viewport tests
  did not pin EXACT layouts/glyphs. Pinning a 4×1 row to `"abcd"` (cell-binning division), specific
  `(value,max)` → exact ramp glyph (the value/max division + the frac*last scale), the row count = 3
  for a height-3 viewport, and the intensity-map's own `n==0` early-return all make the math load-bearing.
- **parse_header_at (feed_read)** — both the discriminator-guard MalformedLine and the
  full-deserialize MalformedLine return `MalformedLine { line_no: 1 }`, so a `line_no`-only assertion
  could not tell them apart. Pinning the DISTINCTIVE guard message ("record-shaped but its
  discriminator is …") kills the `tag != "header"` → `false` mutant.
- **species_movement (prose)** — no test fed a keyframe with an EMPTY biosphere, so the
  `Some(rs) if !rs.biosphere.is_empty()` guard's two branches were never contrasted. A populated vs
  sterile pair pins guard→true / guard→false / delete-`!`.

## JUSTIFIED-equivalent survivors (no input distinguishes them — benign; §E classes)

These 2 are the ONLY remaining missed mutants in the re-run. Both are provably-equivalent (verified by
reasoning + the targeted tests above, which pass under both the original and mutant forms):

| file:line | mutation | function | class | rationale |
|-----------|----------|----------|-------|-----------|
| history.rs:410:14 | `> -> >=` | `fmt_f64` | equivalent (unreachable boundary) | The branch `if x > 0.0 { "+inf" } else { "-inf" }` is reached ONLY inside the `else if x.is_infinite()` arm, so `x` is always `±inf` here — NEVER `0.0`. `+inf > 0.0` ≡ `+inf >= 0.0` (true) and `-inf > 0.0` ≡ `-inf >= 0.0` (false); the only value where `>` and `>=` differ (`x == 0.0`) cannot occur. Output identical for every input. |
| maps.rs:201:43 | `\|\| -> &&` | `intensity_glyph` | equivalent (downstream saturating collapse) | The guard `!value.is_finite() \|\| value <= 0.0 \|\| !max.is_finite() \|\| max <= 0.0` returns the empty glyph. Flipping the `value<=0.0 \|\| !max.is_finite()` join to `&&` only matters when EXACTLY one of those two holds with the others false — but then the fall-through computes `frac = (value/max).clamp(0.0, 1.0)` which collapses ANY non-positive/non-finite `value` to `0.0` → round → the SAME empty glyph, and the SEPARATE `max <= 0.0` disjunct (NOT one of the mutated `\|\|`) still guards the only escaping case (max==0 → divide). So the rendered glyph is identical for every (value, max). The §E "guard `\|\|`/`&&` made redundant by a downstream saturating cast" class. |

### Notes on two near-equivalent maps mutants that the re-run scored DEAD

- **maps.rs:201:27 `|| -> &&` (value-side join)** and **maps.rs:229:10 `>= -> <` in `f64_to_bin`**
  are themselves the SAME downstream-saturating-collapse / boundary-tie equivalence class as the two
  above (a non-positive `value` clamps to the empty glyph regardless; at `x >= top` the fall-through
  `(x as usize).min(last)` already floors to `last`, so `<` yields the identical result). They scored
  DEAD in the re-run because the strengthened maps tests incidentally exercise inputs that also
  perturb them — they are listed under KILLED for honesty, but their underlying class is equivalent;
  no contrived assertion was added for them. The 201:43 and 410:14 survivors above are the residue of
  the same class that NO non-contrived input distinguishes.

## Method note (D-058 / §E)

The split-version gate (`parse_header_at`), the verbatim-label table (`labels::archetype_label_text`,
`climate_band_text`, `tectonic_band_text`), the highlight SELECTION + ORDERING (`severity_rank`,
`render_highlights` accumulator, `beats_section`), the history/prose AGGREGATION + branch SELECTION,
the maps BINNING math, and the live SEEK arithmetic are all genuinely mutation-covered (every flip
that changes a RENDERED VALUE or a SELECTION/ORDERING/GATE decision is killed). Pure prose-assembly
string literals, `writeln!` punctuation, and the two boundary/saturating-collapse equivalents above
are the documented acceptable-survivor classes — justified, not contorted around.
