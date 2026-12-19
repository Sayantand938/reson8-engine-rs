#!/usr/bin/env python3
"""Convert an SFZ instrument to a minimal Decent Sampler (.dspreset) preset.

Usage: sfz-to-dspreset.py <input.sfz> <output.dspreset> [--include-non-attack]

Mapping (OPCODE inheritance is SFZ-standard: <global>/<master> defaults are
overridden by <group>, which is overridden by <region>):

    lokey / hikey           -> loNote / hiNote   (defaults 0 / 127)
    key                     -> loNote == hiNote == key, unless lokey/hikey
                               are given at any level
    pitch_keycenter         -> rootNote          (defaults to `key` if
                               present, else to the clamped lokey)
    lovel / hivel           -> loVel / hiVel     (defaults 1 / 127, clamped)
    sample                  -> path, resolved to an absolute path relative
                               to the .sfz file's directory (backslash
                               separators are normalised to '/')

Note values may be MIDI numbers or note names (C4, F#3, Bbb2, ...).
One Decent Sampler <group> is emitted per SFZ <group> that contributes
samples.  Groups carry no attributes: the bare-group form is what the
proven headless Decent Sampler state loader uses.

Deliberately dropped (a minimal dspreset has no equivalent):
  envelopes (ampeg_*), amp_veltrack, volume/pan/tuning, loop points/mode,
  crossfade curves (xf_in/xf_out), random selection (lorand/hirand),
  <control>/<curve>/<effect> sections, and -- unless
  --include-non-attack is given -- non-note-on material: regions whose
  effective trigger is not `attack` (e.g. Salamander's damper/hammer
  release-noise samples) and regions conditioned on a CC (e.g. its
  sustain-pedal sympathetic-resonance samples, on_locc64/on_hicc64).
  Including those as ordinary attack samples would play damper noise at
  every note-on, so they are skipped by default and counted on stderr.
"""
import argparse
import re
import sys
from pathlib import Path
from xml.etree import ElementTree as ET

NOTE_PC = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}
NOTE_NAME_RE = re.compile(r"^([A-Ga-g])(#{1,2}|b{1,2})?(-?\d+)?$")
CC_COND_RE = re.compile(r"^on_(lo|hi)c+c?\d*$")
TOKEN_RE = re.compile(r"<(\w+)>|([A-Za-z_][A-Za-z0-9_]*)=([^\s<]+)")


def parse_note(value, opcode):
    """MIDI number or note name (C4, F#3, Bbb2) -> int (unclamped)."""
    v = value.strip().strip('"')
    try:
        return int(v)
    except ValueError:
        pass
    m = NOTE_NAME_RE.match(v)
    if not m:
        raise ValueError(f"opcode {opcode}={value!r}: not a note number or name")
    letter, accidentals, octave = m.groups()
    pc = NOTE_PC[letter.upper()]
    if accidentals:
        pc += accidentals.count("#") * 1 - accidentals.count("b") * 1
    octv = int(octave) if octave is not None else 4
    return (octv + 1) * 12 + pc


def clamp_note(n, is_hi):
    if is_hi and n < 0:  # SFZ libraries use e.g. hikey=-1 for "all keys up"
        return 127
    return max(0, min(127, n))


def parse_sfz(text):
    """Return (global_opcodes, [(group_opcodes, [region_opcodes, ...]), ...])."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    text = "\n".join(line.split("//", 1)[0] for line in text.splitlines())
    global_ops = {}
    groups = []
    current_group = None   # (group_ops, regions_list)
    current_ops = None     # dict currently receiving opcode=value pairs
    for header, key, value in TOKEN_RE.findall(text):
        if header:
            header = header.lower()
            if header in ("global", "master"):
                current_ops = global_ops
            elif header == "group":
                current_group = ({}, [])
                groups.append(current_group)
                current_ops = current_group[0]
            elif header == "region":
                if current_group is None:
                    current_group = ({}, [])
                    groups.append(current_group)
                region = {}
                current_group[1].append(region)
                current_ops = region
            else:  # control, curve, effect, sample, ... : ignore contents
                current_ops = None
        elif current_ops is not None:
            current_ops[key.lower()] = value
    return global_ops, groups


def first_note(eff, *names):
    for name in names:
        if name in eff:
            return parse_note(eff[name], name)
    return None


def range_int(eff, name, default, lo_bound, hi_bound):
    if name not in eff:
        return default
    try:
        v = int(float(eff[name]))
    except ValueError:
        raise ValueError(f"opcode {name}={eff[name]!r}: not a number")
    return max(lo_bound, min(hi_bound, v))


def convert(sfz_path, out_path, include_non_attack=False):
    global_ops, groups = parse_sfz(sfz_path.read_text(errors="ignore"))
    base = sfz_path.resolve().parent
    stats = {"samples": 0, "skipped_non_attack": 0, "skipped_cc": 0,
             "skipped_no_sample": 0, "missing": 0, "groups_out": 0}
    missing_examples = []

    root = ET.Element("DecentSampler")
    ui = ET.SubElement(root, "ui")
    ET.SubElement(ui, "keyboard")
    groups_el = ET.SubElement(root, "groups")

    for group_ops, regions in groups:
        group_eff = {**global_ops, **group_ops}
        group_el = None
        for region_ops in regions:
            eff = {**group_eff, **region_ops}
            trigger = eff.get("trigger", "attack").strip('"').lower()
            if not include_non_attack and trigger != "attack":
                stats["skipped_non_attack"] += 1
                continue
            if not include_non_attack and any(CC_COND_RE.match(k) for k in eff):
                stats["skipped_cc"] += 1
                continue
            sample = eff.get("sample")
            if not sample:
                stats["skipped_no_sample"] += 1
                continue

            key_val = first_note(eff, "key")
            lo_raw = first_note(eff, "lokey")
            hi_raw = first_note(eff, "hikey")
            lo_note = clamp_note(lo_raw if lo_raw is not None
                                 else (key_val if key_val is not None else 0), False)
            hi_note = clamp_note(hi_raw if hi_raw is not None
                                 else (key_val if key_val is not None else 127), True)
            if hi_note < lo_note:
                hi_note = lo_note
            root_note = first_note(eff, "pitch_keycenter")
            if root_note is None:
                root_note = key_val if key_val is not None else lo_note
            root_note = clamp_note(root_note, False)

            lo_vel = range_int(eff, "lovel", 1, 1, 127)
            hi_vel = range_int(eff, "hivel", 127, 1, 127)
            if hi_vel < lo_vel:
                hi_vel = lo_vel

            rel = sample.strip().strip('"').replace("\\", "/")
            p = Path(rel)
            abs_path = p if p.is_absolute() else base / p
            try:
                abs_path = abs_path.resolve()
            except (OSError, RuntimeError):
                pass
            if not abs_path.exists():
                stats["missing"] += 1
                if len(missing_examples) < 5:
                    missing_examples.append(str(abs_path))

            if group_el is None:
                group_el = ET.SubElement(groups_el, "group")
                stats["groups_out"] += 1
            ET.SubElement(group_el, "sample", {
                "path": str(abs_path),
                "loNote": str(lo_note),
                "hiNote": str(hi_note),
                "rootNote": str(root_note),
                "loVel": str(lo_vel),
                "hiVel": str(hi_vel),
            })
            stats["samples"] += 1

    ET.indent(root, space="  ")
    xml = '<?xml version="1.0" encoding="UTF-8"?>\n' + ET.tostring(root, encoding="unicode") + "\n"
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(xml)

    print(f"{sfz_path.name} -> {out_path}: {stats['samples']} samples in "
          f"{stats['groups_out']}/{len(groups)} groups "
          f"(skipped: {stats['skipped_non_attack']} non-attack, "
          f"{stats['skipped_cc']} CC-conditioned, "
          f"{stats['skipped_no_sample']} without sample)", file=sys.stderr)
    if stats["missing"]:
        print(f"warning: {stats['missing']} sample files not found, e.g. "
              f"{missing_examples[0]}", file=sys.stderr)
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("input", help=".sfz file")
    ap.add_argument("output", help=".dspreset file to write")
    ap.add_argument("--include-non-attack", action="store_true",
                    help="also emit release-triggered and CC-conditioned regions")
    args = ap.parse_args()
    return convert(Path(args.input), Path(args.output), args.include_non_attack)


if __name__ == "__main__":
    sys.exit(main())