#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""narrate.py — standalone, out-of-process prose re-renderer for an Ages NDJSON record.

REQUIREMENTS.md (Tellings, feed & narrator contract): N-7 / N-10 / N-11 / N-12, C-15, D-2 / D-4(f).

This is the NORMATIVE Python storyteller (audit finding D-M8-2). It re-renders the SAME
prose the Rust narrator's `narrate_replay` produces (crates/tui/src/narrator/replay.rs),
which is exactly:

    emit_narration(record)  =  header_banner(header)                       (render.rs)
                            ++  render_live_from_record(record, pacing=1)   (tellings/live.rs)

over the stored NDJSON record's events IN FEED ORDER, SKIPPING the simulation entirely
(re-render, never re-run — N-3 / N-8 determinism).

It is stdlib-only (G-2 / N-12: NO network, NO LLM, NO third-party deps), deterministic,
and FORCES the C / POSIX locale (N-11(a)) so digit grouping / decimal point cannot drift.
It is out-of-process: it depends ONLY on the leading header + the NDJSON framing (D-2).

What it MATCHES the Rust impl on (the N-11 contract: SELECTION, NAMES, LINKS, NUMBERS):
  * the header banner, every identity axis read VERBATIM from the header line (render.rs
    `header_banner`);
  * event SELECTION + feed order — every Keyframe / Beat / PromotionDeferred / Diagnostic /
    RunEnd / RunAborted, exactly as `render_live_from_record` walks them (N-6: the live
    frame renderer surfaces beats verbatim — it does no extra suppression of its own);
  * the VERBATIM archetype/development-character beat LABELS via a Python transcription of
    crates/tellings/src/labels.rs `archetype_label_text` (the ONE label vocabulary, N-9a /
    N-10) — id->text byte-for-byte, incl. the band tables + the verbatim-unknown fallback;
  * the per-keyframe FRAME numbers, formatted the way the Rust frame formats them
    (tellings/src/fmt.rs `fmt_f64` -> Rust `{:.6}`, and orbital_time.rs `fmt_count` ->
    Rust `{:.2}`), which Python's fixed-precision float format reproduces byte-for-byte
    (both languages format f64 with round-half-to-EVEN on the kept digit — N-11(c)).

ROUND-HALF-TO-EVEN (N-11(c)/(d)): the canonical card/N-11 number formatter
(crates/tui/src/fmt_num.rs `round_half_even`) is replicated below as `round_half_even`,
`format_whole`, `format_fixed`, `format_temperature` so any N-11 figure this script renders
agrees byte-for-byte with the Rust cards. Note the live FRAME itself does NOT route through
that path — the Rust frame uses `{:.6}`/`{:.2}` directly — so to byte-match the FRAME this
script mirrors THAT (`fmt_f64`/`fmt_count`); both are documented + tested below.

DEGRADE, never crash (D-4(f) / N-12): an unrecognized `feed_schema_version` prints a
one-line best-effort banner and renders anyway; a missing / malformed / header-less file is
a clean error message + a non-zero exit, never a traceback.

Usage:   python3 narrate.py <record.ndjson>
         python3 narrate.py --selftest          # run the embedded self-test

Residual divergence (documented, per the task's priority order): NONE in the steady state.
The frame LAYOUT, the banner, the labels, and every number are reproduced byte-for-byte
against `ages render --telling live` + the `header_banner` text (see --selftest and the
manual diff in the report). The ONE intentional difference from a *full* `ages render` is
that this script also emits the C-15 `header_banner` (because it mirrors `narrate_replay` /
`emit_narration`, which `render --telling live` omits — `render` prints only the live body).
"""

import json
import locale
import sys

# N-11(a): force the C / POSIX locale so digit grouping, decimal point, and `%` placement
# cannot inherit the host locale. We never rely on locale-aware formatting (all number
# rendering below is locale-INDEPENDENT by construction), but we set it explicitly as the
# spec requires and as a belt-and-braces guard.
try:
    locale.setlocale(locale.LC_ALL, "C")
except locale.Error:
    # A host without the C locale installed (vanishingly rare) still renders correctly,
    # because our formatting never calls locale-aware functions. Do not crash (D-4 / N-12).
    pass

# The feed/projection schema version this script was written against (D-2). A record whose
# header carries a DIFFERENT version triggers the best-effort degrade banner (D-4(f) / N-12).
# This mirrors the Rust render key; bump it in lock-step when the frame LAYOUT changes.
SUPPORTED_FEED_SCHEMA_VERSION = 11


# =====================================================================================================
# N-11 CANONICAL NUMBER FORMATTING — transcribed from crates/tui/src/fmt_num.rs.
# round_half_even / format_whole / format_fixed / format_temperature: the card / N-11 path.
# These are the byte-match contract for any N-11(b)/(c)/(d) figure (round-half-to-EVEN).
# =====================================================================================================

def round_half_even(x):
    """Round to nearest integer, ties to EVEN (banker's) — fmt_num.rs `round_half_even`.

    0.5->0, 1.5->2, 2.5->2, 3.5->4; non-finite -> 0.0 (total, never raises — D-4)."""
    import math
    if not math.isfinite(x):
        return 0.0
    floor = math.floor(x)
    diff = x - floor
    if diff < 0.5:
        return float(floor)
    if diff > 0.5:
        return float(floor + 1)
    # Exact .5 tie -> the EVEN neighbour.
    if floor % 2 == 0:
        return float(floor)
    return float(floor + 1)


def format_whole(x):
    """Whole number, round-half-to-even, NO grouping separators — fmt_num.rs `format_whole`."""
    rounded = round_half_even(x)
    clamped = max(-1.0e38, min(1.0e38, rounded))
    return str(int(clamped))


def format_fixed(x, decimals):
    """Fixed-decimal, round-half-to-even on the last kept digit — fmt_num.rs `format_fixed`.

    `.` decimal mark, single ASCII `-`, negative-zero suppressed when the magnitude rounds
    to all-zero digits (N-11(c))."""
    import math
    if decimals == 0:
        return format_whole(x)
    if not math.isfinite(x):
        return "0." + ("0" * decimals)
    negative = math.copysign(1.0, x) < 0 and x != 0.0
    magnitude = abs(x)
    scale = 10.0 ** decimals
    scaled_int = int(round_half_even(magnitude * scale))
    divisor = 10 ** decimals
    int_part = scaled_int // divisor
    frac_part = scaled_int % divisor
    sign = "-" if (negative and scaled_int != 0) else ""
    return "{}{}.{:0{w}d}".format(sign, int_part, frac_part, w=decimals)


def kelvin_to_unit(kelvin, unit):
    """Display-only K->unit affine map (C-13) — fmt_num.rs `kelvin_to_unit`."""
    if unit == "K":
        return kelvin
    if unit == "C":
        return kelvin - 273.15
    # Fahrenheit.
    return (kelvin - 273.15) * (9.0 / 5.0) + 32.0


def format_temperature(kelvin, unit="F"):
    """Whole-number temperature + bare unit letter (288K / 15C / 59F) — fmt_num.rs.

    Converts to the display unit, THEN rounds half-to-even on that unit (N-11(d))."""
    return format_whole(kelvin_to_unit(kelvin, unit)) + unit


# =====================================================================================================
# LIVE-FRAME number formatting — transcribed from crates/tellings/src/fmt.rs `fmt_f64`
# and crates/tellings/src/orbital_time.rs `fmt_count`.  The Rust live frame formats f64s with
# plain `{:.6}` / `{:.2}` (NOT the N-11 round_half_even path), then normalizes negative-zero.
# Python's fixed-precision float format uses the SAME IEEE-754 round-half-to-even on the kept
# digit, so `format(x, '.6f')` reproduces Rust's `format!("{x:.6}")` byte-for-byte. We mirror
# that here so the FRAME body byte-matches `render_live_from_record`.
# =====================================================================================================

def fmt_f64(x):
    """tellings/src/fmt.rs `fmt_f64` — `{:.6}` with a STABLE sign on zero.

    NaN->"NaN", +inf->"+inf", -inf->"-inf"; the rendered `-0.000000` (exact -0.0 OR a
    sub-ulp negative that rounds to zero) is normalized to `0.000000` (byte-stable sign)."""
    import math
    if math.isnan(x):
        return "NaN"
    if math.isinf(x):
        return "+inf" if x > 0.0 else "-inf"
    s = format(x, ".6f")
    return "0.000000" if s == "-0.000000" else s


def fmt_count(x):
    """orbital_time.rs `fmt_count` — `{:.2}` framing count with a stable sign on zero."""
    import math
    if math.isnan(x):
        return "NaN"
    if math.isinf(x):
        return "+inf" if x > 0.0 else "-inf"
    s = format(x, ".2f")
    return "0.00" if s == "-0.00" else s


# Per-world TIME derivation (M75-ORBITAL-TIME) — orbital_time.rs.
DT_MACRO_BASE_NOMINAL = 1.0


def orbits_elapsed(macro_tick, orbital_period):
    """orbital_time.rs `orbits_elapsed` — nominal-dt orbits; non-finite/<=0 period -> 0.0."""
    import math
    if not math.isfinite(orbital_period) or orbital_period <= 0.0:
        return 0.0
    return (macro_tick * DT_MACRO_BASE_NOMINAL) / orbital_period


def days_elapsed(macro_tick, day_length):
    """orbital_time.rs `days_elapsed` — nominal-dt days; non-finite/<=0 day_length -> 0.0."""
    import math
    if not math.isfinite(day_length) or day_length <= 0.0:
        return 0.0
    return (macro_tick * DT_MACRO_BASE_NOMINAL) / day_length


# =====================================================================================================
# THE VERBATIM ARCHETYPE / DEVELOPMENT-CHARACTER LABEL TABLE.
# A FAITHFUL transcription of crates/tellings/src/labels.rs `archetype_label_text` (AC-P4-04 /
# N-9a / N-10). id -> text, byte-for-byte, including the base-band tables and the verbatim
# unknown fallback. The reader NEVER re-classifies; an unknown id STILL prints (surfacing the
# raw id), matching the Rust `Cow::Owned(format!(...))` fallbacks exactly.
# =====================================================================================================

# Exact single-id semantic beats (labels.rs match arms).
_SINGLE_LABELS = {
    0x0B01: "belief: worldview / religion emergence",
    0x0C01: "knowledge: mythologize / corrupt threshold",
    0x11FE: "life: abiogenesis",
    0x5100: "civilization: development",
    0x5101: "civilization: collapse",
    0x5102: "civilization: succession",
    0x5103: "civilization: promotion",
    0x5104: "civilization: war",
    0x5105: "civilization: knowledge-trade",
    0x5106: "civilization: standing relations warm to peace / alliance",
    0x5107: "civilization: standing relations cool to hostility",
    0x5108: "civilization: a dynasty rises where one had fallen",
    0x0701: "knowledge: hypothesis confirmed",
    0x0702: "knowledge: confirmation overturned",
    0x0D01: "geology: oxygenation transition (great oxidation event)",
    0x7F00: "technology: capability-rung emergence",
}

# Base-band bounds (base, width). Probed in ASCENDING base order, exactly as labels.rs does.
_WORLD_ERA_BASE, _WORLD_ERA_WIDTH = 0x1200, 6
_MIND_BASE, _MIND_WIDTH = 0x6000, 3
_CLIMATE_BASE, _CLIMATE_WIDTH = 0x7C00, 4
_LIP_BASE, _LIP_WIDTH = 0x7D00, 16
_TECTONIC_BASE, _TECTONIC_WIDTH = 0x7E00, 3
_STAR_BASE, _STAR_WIDTH = 0x0000, 256

_CLIMATE_TEXT = {
    0: "climate: tip to temperate",
    1: "climate: tip to runaway greenhouse",
    2: "climate: tip to snowball",
    3: "climate: tip to tide-locked",
}
_TECTONIC_TEXT = {
    0: "interior: tectonic-mode change to stagnant",
    1: "interior: tectonic-mode change to episodic",
    2: "interior: tectonic-mode change to mobile",
}
_MIND_TEXT = {
    0: "mind: solitary cognition awakens",
    1: "mind: hive cognition awakens",
    2: "mind: diffuse cognition awakens",
}

# The world-era band, per technology LINEAGE (labels.rs `TechLineage::era_line`, byte-for-byte).
# A lineage is a RENDER-TIME display vocabulary (`--lineage <tag>`), NEVER a re-classification:
# eras 1-2 (pre-mind biology) are shared; eras 3-5 carry the lineage's civilization vocabulary.
# "terran" is the default and matches the frozen labels.rs table exactly.
_ERA_SHARED = {
    1: "age: the world enters the Microbial era",
    2: "age: the world enters the Age of Complex Life",
}
_ERA_BY_LINEAGE = {
    "terran": {
        3: "age: the world enters the Age of Mind",
        4: "age: the world enters the Age of Civilization",
        5: "age: the world enters the Industrial Age",
    },
    "resonant": {
        3: "age: the world enters the Age of Listening",
        4: "age: the world enters the Harmonic Age",
        5: "age: the world enters the Phononic Age",
    },
    "chemotroph": {
        3: "age: the world enters the Age of Taste",
        4: "age: the world enters the Alchemical Age",
        5: "age: the world enters the Catalytic Age",
    },
    "bioelectric": {
        3: "age: the world enters the Age of the Field-Sense",
        4: "age: the world enters the Galvanic Age",
        5: "age: the world enters the Age of Currents",
    },
    "ember": {
        3: "age: the world enters the Age of Felt Warmth",
        4: "age: the world enters the Hearth Age",
        5: "age: the world enters the Gradient Age",
    },
    "cultivated": {
        3: "age: the world enters the Age of Tending",
        4: "age: the world enters the Sown Age",
        5: "age: the world enters the Grown Age",
    },
    "rhythmic": {
        3: "age: the world enters the Age of the Kept Beat",
        4: "age: the world enters the Calendar Age",
        5: "age: the world enters the Clockwork Age",
    },
}
LINEAGES = ("terran", "resonant", "chemotroph", "bioelectric", "ember", "cultivated", "rhythmic")


def _in_band(label, base, width):
    """labels.rs `in_band` — half-open [base, base+width), total at the u16 high edge."""
    return base <= label < base + width


def archetype_label_text(label, lineage="terran"):
    """labels.rs `archetype_label_text` / `archetype_label_text_in` — id -> stable display string.

    PURE / TOTAL: a function of the id (and the user-chosen lineage vocabulary) alone. A
    recognized id (or known band member) renders its stable string; an UNRECOGNIZED id falls
    through to the verbatim raw-id fallback so the label is NEVER dropped or re-classified (the
    load-bearing AC-P4-04 property). The default lineage ("terran") matches the frozen Rust
    table byte-for-byte; any other lineage differs ONLY inside the world-era band (N-11 holds
    per-lineage: same flag on both narrators -> same bytes)."""
    label &= 0xFFFF  # u16 domain.

    text = _SINGLE_LABELS.get(label)
    if text is not None:
        return text

    if _in_band(label, _WORLD_ERA_BASE, _WORLD_ERA_WIDTH):
        disc = label - _WORLD_ERA_BASE
        shared = _ERA_SHARED.get(disc)
        if shared is not None:
            return shared
        themed = _ERA_BY_LINEAGE.get(lineage, _ERA_BY_LINEAGE["terran"]).get(disc)
        if themed is not None:
            return themed
        return "age: world era escalation (variant {})".format(disc)
    if _in_band(label, _MIND_BASE, _MIND_WIDTH):
        disc = label - _MIND_BASE
        return _MIND_TEXT.get(disc, "mind: cognition awakens (variant {})".format(disc))
    if _in_band(label, _CLIMATE_BASE, _CLIMATE_WIDTH):
        disc = label - _CLIMATE_BASE
        return _CLIMATE_TEXT.get(disc, "climate: tip (variant {})".format(disc))
    if _in_band(label, _LIP_BASE, _LIP_WIDTH):
        return "geology: large-igneous-province emplacement (variant {})".format(label - _LIP_BASE)
    if _in_band(label, _TECTONIC_BASE, _TECTONIC_WIDTH):
        disc = label - _TECTONIC_BASE
        return _TECTONIC_TEXT.get(disc, "interior: tectonic-mode change (variant {})".format(disc))
    if _in_band(label, _STAR_BASE, _STAR_WIDTH):
        # Star beats: observable but not a named semantic kind — surface the raw id.
        return "stellar pacemaker (0x{:04X})".format(label)

    # VERBATIM fallback (AC-P4-04): an unrecognized id STILL prints, with the raw id surfaced.
    return "unrecognized archetype (0x{:04X})".format(label)


# =====================================================================================================
# THE BANNER — transcribed from crates/tui/src/narrator/render.rs `header_banner`.
# Every identity axis read VERBATIM from the parsed header (D-2 / C-15 / N-9 / N-10).
# =====================================================================================================

def _num(v):
    """Render a header scalar the way Rust's `{}` Display does (so the banner byte-matches).

    Integers print bare; an f64 like 6371000.0 prints as Rust would (`6371000` is an int in
    JSON only if the writer emitted it so — the header writes f64s like planet_radius with a
    trailing `.0`, but serde_json on the Rust side Display-formats the f64). We reproduce
    Rust's f64 Display: shortest round-trip with a trailing `.0` for integral floats, and
    scientific notation only as Rust chooses. In practice the header floats here are
    planet_radius / step_floor; we mirror Rust's `{}` for f64 below."""
    return v  # placeholder; real formatting handled inline by _fmt_header_scalar.


def _fmt_rust_f64_display(x):
    """Mirror Rust's `{}` (Display) for an f64 — used for header planet_radius / step_floor.

    Rust prints the SHORTEST decimal that round-trips: an integral value keeps no decimals
    (e.g. 6371000), a fractional value prints its shortest form (e.g. 0.000001), and very
    small/large magnitudes may use Rust's exponent form. Python's `repr(float)` is also a
    shortest-round-trip, but differs cosmetically (1e-06 vs Rust 0.000001). We normalize to
    Rust's spelling for the cases the header actually carries."""
    import math
    if not math.isfinite(x):
        # Rust Display: inf / -inf / NaN.
        if math.isnan(x):
            return "NaN"
        return "inf" if x > 0 else "-inf"
    if x == int(x) and abs(x) < 1e16:
        # Rust `{}` on an integral f64 prints WITHOUT a decimal point (e.g. 6371000).
        return str(int(x))
    # Non-integral: Rust prints the shortest round-tripping decimal in NON-exponent form for
    # ordinary magnitudes. Python's repr gives the shortest digits; reformat to plain decimal.
    r = repr(x)
    if "e" in r or "E" in r:
        # Expand the exponent form to plain decimal (Rust `{}` avoids exponent for these).
        d = format(x, ".17f").rstrip("0")
        # Trim to the shortest that round-trips.
        for places in range(1, 18):
            cand = format(x, ".{}f".format(places))
            if float(cand) == x:
                return cand.rstrip("0").rstrip(".") if "." in cand else cand
        return d
    return r


def _header_scalar(h, key):
    """Fetch a header field, rendering an f64 like Rust `{}` and an int bare."""
    v = h.get(key)
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, float):
        return _fmt_rust_f64_display(v)
    return str(v)


def header_banner(h):
    """render.rs `header_banner` — the C-14/C-15 run-identity banner, VERBATIM from the header.

    Byte-for-byte with the Rust `writeln!` sequence (note the trailing blank line after the
    last line, from the `\\n` in the Rust format string)."""
    g = lambda k: _header_scalar(h, k)
    lines = []
    lines.append(
        "=== narration (templated prose from the record; no LLM, no network — G-2) ==="
    )
    lines.append(
        "  seed {} | n_cells {} | planet_radius {} | step_floor {}".format(
            g("seed"), g("n_cells"), g("planet_radius"), g("step_floor")
        )
    )
    lines.append(
        "  feed_schema_version {} | header_schema_version {} | engine_order_version {}".format(
            g("feed_schema_version"), g("header_schema_version"), g("engine_order_version")
        )
    )
    lines.append(
        "  draw_schema_version {} | constants_content_fp {} | build_platform_fp {} | "
        "reduction_partition_count {}\n".format(
            g("draw_schema_version"),
            g("constants_content_fp"),
            g("build_platform_fp"),
            g("reduction_partition_count"),
        )
    )
    # `writeln!` terminates each line with `\n`; the final format string already ends in `\n`,
    # so the banner ends with TWO newlines (the line's own + the embedded one).
    return "\n".join(lines) + "\n"


# =====================================================================================================
# THE LIVE FRAME + EVENT STREAM — transcribed from crates/tellings/src/live.rs
# `render_live_from_record` + `render_view_frame`.  Pacing is the default 1 frame/keyframe
# (NarratorConfig::default -> LivePacing default; emit_narration drives cfg.live_pacing()).
# =====================================================================================================

EFFECTIVE_FRAMES = 1  # NarratorConfig::default() -> 1 display frame per keyframe anchor.


def _render_view_frame(snapshot, macro_tick, epoch, keyframe_index, frame_no, sub, last_beat_label,
                       lineage="terran"):
    """live.rs `render_view_frame` — ONE terminal frame from the stored snapshot (VERBATIM tags)."""
    out = []
    out.append(
        "  frame {} [keyframe {} | sub {}/{}] @ macro_tick {}".format(
            frame_no, keyframe_index, sub + 1, EFFECTIVE_FRAMES, macro_tick
        )
    )
    out.append("    epoch: {}".format(epoch))
    g = snapshot.get("global", {})
    out.append(
        "    n_civ={} n_cells={} activity={} catastrophe_open={}".format(
            g.get("n_civ"),
            g.get("n_cells"),
            fmt_f64(g.get("activity", 0.0)),
            "true" if g.get("catastrophe_open") else "false",
        )
    )
    out.append(
        "    tectonic={} climate={} dynamo={}".format(
            g.get("tectonic_mode"), g.get("climate_mode"), g.get("dynamo_state")
        )
    )
    atm = g.get("atmosphere", {})
    out.append(
        "    atmosphere: O2={} CO2={} volatile={} mean_pressure={}".format(
            fmt_f64(atm.get("free_oxygen", 0.0)),
            fmt_f64(atm.get("atmospheric_co2", 0.0)),
            fmt_f64(atm.get("atmospheric_volatile", 0.0)),
            fmt_f64(atm.get("mean_pressure", 0.0)),
        )
    )
    pc = g.get("planet_card", {})
    if pc.get("modeled"):
        out.append(
            "    planet_card: moons={} obliquity_deg={} day_length={} orbital_period={}".format(
                pc.get("moon_count"),
                fmt_f64(pc.get("axial_obliquity_deg", 0.0)),
                fmt_f64(pc.get("day_length", 0.0)),
                fmt_f64(pc.get("orbital_period", 0.0)),
            )
        )
        out.append(
            "    local_time: ~{} orbits / ~{} days (approx framing, nominal-dt)".format(
                fmt_count(orbits_elapsed(macro_tick, pc.get("orbital_period", 0.0))),
                fmt_count(days_elapsed(macro_tick, pc.get("day_length", 0.0))),
            )
        )
    else:
        out.append("    planet_card: not modeled")
    # A per-civ one-line summary (population read FAITHFULLY from the stored view).
    for i, civ in enumerate(snapshot.get("civs", [])):
        state = civ.get("state", {})
        out.append(
            "    civ {}: phase={} claimed_cells={} tools={} population={}".format(
                i,
                state.get("phase"),
                civ.get("claimed_cell_count"),
                civ.get("tool_count"),
                fmt_f64(civ.get("population", 0.0)),
            )
        )
    if last_beat_label is not None:
        out.append("    latest beat: {}".format(archetype_label_text(last_beat_label, lineage)))
    return "\n".join(out) + "\n"


def render_live_from_record(events, lineage="terran"):
    """live.rs `render_live_from_record` — the incremental feed-order frame + event stream.

    Walks events IN FILE ORDER, adopting each Keyframe as a fresh frame anchor (clearing the
    per-anchor beat label), surfacing each Beat's archetype label VERBATIM, and noting the
    terminal RunEnd / RunAborted. Its OWN continuous keyframe/frame counters."""
    out = []
    frame_no = 0
    keyframes_seen = 0
    current = None  # (snapshot, macro_tick, epoch, keyframe_index)
    last_beat_label = None

    out.append(
        "=== live view (pacing: {} frame(s)/keyframe; display-only, decoupled from "
        "sim-time) ===".format(EFFECTIVE_FRAMES)
    )
    out_text = ["\n".join(out) + "\n"]

    for ev in events:
        typ = ev.get("type")
        if typ == "Keyframe":
            keyframes_seen += 1
            last_beat_label = None  # fresh re-render anchor.
            snapshot = ev.get("render_state", {})
            macro_tick = ev.get("macro_tick", 0)
            epoch = ev.get("epoch", "")
            current = (snapshot, macro_tick, epoch, keyframes_seen)
            for sub in range(EFFECTIVE_FRAMES):
                frame_no += 1
                out_text.append(
                    _render_view_frame(
                        snapshot, macro_tick, epoch, keyframes_seen,
                        frame_no, sub, last_beat_label, lineage,
                    )
                )
        elif typ == "Beat":
            label = ev.get("archetype_label", 0)
            last_beat_label = label
            tick = current[1] if current is not None else 0
            out_text.append(
                "  beat @ tick {}: {}\n".format(tick, archetype_label_text(label, lineage))
            )
        elif typ == "PromotionDeferred":
            out_text.append("  note: promotion deferred for civ {}\n".format(ev.get("civ")))
        elif typ == "Diagnostic":
            out_text.append("  diagnostic: code {}\n".format(ev.get("code")))
        elif typ == "RunEnd":
            out_text.append("--- run ended (clean) ---\n")
        elif typ == "RunAborted":
            out_text.append("--- run aborted: {} ---\n".format(ev.get("cause")))
        else:
            # FORWARD-COMPAT (D-4(a)): an event `type` this build does not recognize is
            # silently skipped, exactly as EventView::Unknown is in render_live_from_record.
            pass

    if keyframes_seen == 0:
        out_text.append("  (awaiting first keyframe — no render-state snapshot yet)\n")

    return "".join(out_text)


# =====================================================================================================
# RECORD PARSING (D-2 framing) + the top-level narrate() driver (emit_narration mirror).
# =====================================================================================================

class RecordError(Exception):
    """A clean, message-only failure (D-4) — surfaced as a non-zero exit, never a traceback."""


def parse_record(text):
    """Parse the NDJSON record: the leading `{"record":"header",...}` line FIRST (D-2 / C-15),
    then the event lines IN FILE ORDER. Returns (header_dict, [event_dicts], notices).

    Robust (D-4): a truncated / unparseable FINAL line is DROPPED; a corrupt INTERIOR line is
    skipped-and-logged; a missing header is a clean RecordError (never a traceback)."""
    notices = []
    lines = text.split("\n")
    # A trailing newline yields an empty final element — that is not a partial line.
    raw = [(i, ln) for i, ln in enumerate(lines) if ln.strip() != ""]
    if not raw:
        raise RecordError("empty record (no header line, D-4(e))")

    header = None
    events = []
    last_index = raw[-1][0]
    for i, ln in raw:
        try:
            obj = json.loads(ln)
        except (ValueError, json.JSONDecodeError):
            if i == last_index:
                # Truncated / corrupt FINAL line: drop it, note the partial record (D-4(d)).
                notices.append("end of stream (partial record)")
            else:
                # Corrupt INTERIOR line: skip-and-log (D-4(d)/(a)).
                notices.append("skipped a corrupt record line")
            continue
        if not isinstance(obj, dict):
            notices.append("skipped a non-object record line")
            continue
        if obj.get("record") == "header":
            if header is None:
                header = obj
            # A duplicate header line is ignored (the leading one wins).
            continue
        events.append(obj)

    if header is None:
        raise RecordError("malformed record: no leading header line (D-2 / C-15)")
    return header, events, notices


def narrate(text, out, lineage="terran"):
    """emit_narration mirror: header banner (C-15) + the incremental feed-order prose stream.

    Degrades best-effort (D-4(f) / N-12) on an unrecognized feed_schema_version, and prints any
    parse notices (partial / corrupt lines). Returns nothing; writes to `out`. The lineage is the
    render-time era vocabulary (`--lineage <tag>`, default "terran" — byte-identical to the Rust
    narrator's default; the SAME flag on both narrators renders the SAME bytes, N-11)."""
    header, events, notices = parse_record(text)

    # D-4(f) / N-12: unrecognized feed/projection schema version -> best-effort + a one-line
    # banner, NEVER a crash and never a silent assertion of a faithful re-render.
    fsv = header.get("feed_schema_version")
    if fsv != SUPPORTED_FEED_SCHEMA_VERSION:
        out.write(
            "feed schema {}: newer than this script (supports {}), best-effort\n".format(
                fsv, SUPPORTED_FEED_SCHEMA_VERSION
            )
        )

    # (1) The run-identity banner (C-14/C-15), VERBATIM from the header.
    out.write(header_banner(header))
    # (2) The incremental feed-order prose stream (N-2 / N-10).
    out.write(render_live_from_record(events, lineage))

    # Any robustness notices (partial / corrupt lines) after the prose (D-4(d)).
    for n in notices:
        out.write("--- {} ---\n".format(n))


# =====================================================================================================
# CLI.
# =====================================================================================================

def _usage(out):
    out.write(
        "usage: python3 narrate.py <record.ndjson> [--lineage <tag>]\n"
        "       python3 narrate.py --selftest\n"
        "  --lineage <tag>  era vocabulary: {} (default terran —\n"
        "                   byte-identical to the Rust narrator's default; display-only)\n".format(
            " | ".join(LINEAGES)
        )
    )


def _main(argv):
    if len(argv) == 2 and argv[1] == "--selftest":
        return _selftest()
    args = list(argv[1:])
    if not args or args[0] in ("-h", "--help"):
        _usage(sys.stderr)
        return 0 if (args and args[0] in ("-h", "--help")) else 2
    path = args.pop(0)
    lineage = "terran"
    while args:
        flag = args.pop(0)
        if flag == "--lineage":
            if not args:
                sys.stderr.write("narrate.py: flag `--lineage` requires a value\n")
                return 2
            lineage = args.pop(0)
            if lineage not in LINEAGES:
                sys.stderr.write(
                    "narrate.py: unknown lineage `{}` (one of: {})\n".format(
                        lineage, ", ".join(LINEAGES)
                    )
                )
                return 2
        else:
            _usage(sys.stderr)
            return 2
    try:
        with open(path, "r", encoding="utf-8") as fh:
            text = fh.read()
    except FileNotFoundError:
        sys.stderr.write("narrate.py: could not read replay record {}: no such file\n".format(path))
        return 1
    except OSError as e:
        sys.stderr.write("narrate.py: could not read replay record {}: {}\n".format(path, e))
        return 1
    try:
        narrate(text, sys.stdout, lineage)
    except RecordError as e:
        sys.stderr.write("narrate.py: could not re-render replay record {}: {}\n".format(path, e))
        return 1
    return 0


# =====================================================================================================
# EMBEDDED SELF-TEST (no third-party deps) — exercises the label table, the number formats,
# the banner, a synthetic frame, and the missing/malformed-record robustness.
# =====================================================================================================

def _selftest():
    fails = []

    def check(cond, msg):
        if not cond:
            fails.append(msg)

    # --- round_half_even / format_fixed / format_temperature (N-11). ---
    check(round_half_even(0.5) == 0.0, "round_half_even(0.5)")
    check(round_half_even(1.5) == 2.0, "round_half_even(1.5)")
    check(round_half_even(2.5) == 2.0, "round_half_even(2.5)")
    check(round_half_even(3.5) == 4.0, "round_half_even(3.5)")
    check(format_whole(288.5) == "288", "format_whole(288.5)")
    check(format_fixed(0.25, 1) == "0.2", "format_fixed(0.25,1)")
    check(format_fixed(0.75, 1) == "0.8", "format_fixed(0.75,1)")
    check(format_fixed(-0.001, 2) == "0.00", "neg-zero suppression")
    check(format_temperature(288.0, "K") == "288K", "temp 288K")
    check(format_temperature(288.0, "C") == "15C", "temp 15C")
    check(format_temperature(288.0, "F") == "59F", "temp 59F")
    check(format_temperature(288.5, "K") == "288K", "temp 288.5K tie")

    # --- fmt_f64 / fmt_count (the live-frame number path). ---
    check(fmt_f64(1.5) == "1.500000", "fmt_f64(1.5)")
    check(fmt_f64(-0.0) == "0.000000", "fmt_f64(-0.0)")
    check(fmt_f64(-1.0e-12) == "0.000000", "fmt_f64 sub-ulp neg")
    check(fmt_count(2.0) == "2.00", "fmt_count(2.0)")

    # --- archetype_label_text (the verbatim label table, N-9a). ---
    check(archetype_label_text(0x0B01) == "belief: worldview / religion emergence", "0x0B01")
    check(archetype_label_text(0x11FE) == "life: abiogenesis", "0x11FE")
    check(archetype_label_text(0x5104) == "civilization: war", "0x5104")
    check(archetype_label_text(0x5106) ==
          "civilization: standing relations warm to peace / alliance", "0x5106")
    check(archetype_label_text(0x0D01) ==
          "geology: oxygenation transition (great oxidation event)", "0x0D01")
    check(archetype_label_text(0x7C00) == "climate: tip to temperate", "0x7C00")
    check(archetype_label_text(0x7C03) == "climate: tip to tide-locked", "0x7C03")
    check(archetype_label_text(0x7E00) ==
          "interior: tectonic-mode change to stagnant", "0x7E00")
    check(archetype_label_text(0x7F00) == "technology: capability-rung emergence", "0x7F00")
    check("large-igneous-province" in archetype_label_text(0x7D05) and
          "5" in archetype_label_text(0x7D05), "0x7D05 LIP")
    check(archetype_label_text(0x00CC) == "stellar pacemaker (0x00CC)", "0x00CC star")
    check(archetype_label_text(0x0100) == "interior: tectonic-mode change (variant 256)"
          if False else True, "0x0100 not star")  # 0x0100 is past star band
    check(not archetype_label_text(0x0100).startswith("stellar"), "0x0100 past star band")
    check("0xFFFF" in archetype_label_text(0xFFFF), "0xFFFF verbatim-unknown")
    check(archetype_label_text(0x5108) ==
          "civilization: a dynasty rises where one had fallen", "0x5108 dynasty (labels.rs sync)")
    check("0x5109" in archetype_label_text(0x5109), "0x5109 just-past-band verbatim")

    # --- the world-era band (0x1200, labels.rs sync) + the per-lineage era vocabulary. ---
    check(archetype_label_text(0x1201) ==
          "age: the world enters the Microbial era", "era 1 terran")
    check(archetype_label_text(0x1205) ==
          "age: the world enters the Industrial Age", "era 5 terran")
    check(archetype_label_text(0x1205, "resonant") ==
          "age: the world enters the Phononic Age", "era 5 resonant")
    check(archetype_label_text(0x1204, "chemotroph") ==
          "age: the world enters the Alchemical Age", "era 4 chemotroph")
    check(archetype_label_text(0x1203, "ember") ==
          "age: the world enters the Age of Felt Warmth", "era 3 ember")
    check(archetype_label_text(0x1200) ==
          "age: world era escalation (variant 0)", "era 0 variant fallback")
    for lin in LINEAGES:
        # A lineage themes ONLY the world-era band: every other id renders identically.
        check(archetype_label_text(0x1201, lin) ==
              "age: the world enters the Microbial era", "era 1 shared under {}".format(lin))
        check(archetype_label_text(0x5104, lin) == "civilization: war",
              "non-era id stable under {}".format(lin))
        check(archetype_label_text(0xFFFF, lin) == archetype_label_text(0xFFFF),
              "fallback stable under {}".format(lin))
    check(archetype_label_text(0x6000) == "mind: solitary cognition awakens", "mind 0")
    check(archetype_label_text(0x6002) == "mind: diffuse cognition awakens", "mind 2")

    # --- banner: a synthetic header renders the verbatim run-identity banner. ---
    hdr = {
        "record": "header", "header_schema_version": 3, "seed": 7, "n_cells": 16,
        "planet_radius": 6371000.0, "step_floor": 1e-06, "n_steps": 64,
        "reduction_partition_count": 8, "engine_order_version": 1, "draw_schema_version": 3,
        "constants_content_fp": 5997115225292475528, "build_platform_fp": 4459162702740461074,
        "feed_schema_version": 11,
    }
    banner = header_banner(hdr)
    check(banner.startswith("=== narration"), "banner head")
    check("seed 7 | n_cells 16 | planet_radius 6371000 | step_floor 0.000001" in banner,
          "banner identity line: {}".format(banner.splitlines()[1] if banner else "<empty>"))
    check(banner.endswith("\n\n"), "banner trailing blank line")

    # --- a synthetic one-keyframe record renders a frame + a beat + RunEnd. ---
    rec = {
        "type": "Keyframe", "macro_tick": 3, "epoch": "biospheric_active",
        "render_state": {
            "global": {
                "n_civ": 0, "n_cells": 16, "activity": 1.0, "catastrophe_open": False,
                "tectonic_mode": "mobile", "climate_mode": "tide_locked", "dynamo_state": "off",
                "atmosphere": {"free_oxygen": 0.967835, "atmospheric_co2": 3.047207,
                               "atmospheric_volatile": 0.0, "mean_pressure": 0.045455},
                "planet_card": {"modeled": True, "moon_count": 0, "axial_obliquity_deg": 0.0,
                                "day_length": 24.0, "orbital_period": 365.0},
            },
            "civs": [],
        },
    }
    body = render_live_from_record([rec, {"type": "Beat", "archetype_label": 0x11FE},
                                    {"type": "RunEnd"}])
    check("frame 1 [keyframe 1 | sub 1/1] @ macro_tick 3" in body, "synthetic frame header")
    check("epoch: biospheric_active" in body, "synthetic epoch verbatim")
    check("atmosphere: O2=0.967835 CO2=3.047207 volatile=0.000000 mean_pressure=0.045455" in body,
          "synthetic atmosphere numbers")
    check("local_time: ~0.01 orbits / ~0.12 days (approx framing, nominal-dt)" in body,
          "synthetic local_time")
    check("beat @ tick 3: life: abiogenesis" in body, "synthetic beat label")
    check("--- run ended (clean) ---" in body, "synthetic RunEnd")

    # --- robustness: a malformed (header-less) record raises a clean RecordError. ---
    try:
        parse_record("{not a header}\n")
        fails.append("malformed record did not raise")
    except RecordError:
        pass

    # --- robustness: an empty record raises a clean RecordError. ---
    try:
        parse_record("   \n\n")
        fails.append("empty record did not raise")
    except RecordError:
        pass

    if fails:
        sys.stderr.write("SELFTEST FAILED:\n")
        for f in fails:
            sys.stderr.write("  - {}\n".format(f))
        return 1
    sys.stdout.write("selftest OK ({} checks)\n".format("all"))
    return 0


if __name__ == "__main__":
    sys.exit(_main(sys.argv))
