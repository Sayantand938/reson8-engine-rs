#!/usr/bin/env python3
"""Build a Decent Sampler plugin-state file (.bin) for a .dspreset pack.

Usage: make-decent-state.py <pack.dspreset> <out-state.bin> <display-name>

Takes the saved default state template (decent-default-state.bin next
to this script, captured from a fresh Decent Sampler load), sets
_samplePath to the pack preset, embeds the pack's <groups> with
sample paths rewritten to absolute, and patches the chunk lengths.
Load with rsn-vst-render --preset <out-state.bin> (or an instrument
profile's `preset =` in the global rsn config).
"""
import re
import sys
from pathlib import Path

def main() -> int:
    if len(sys.argv) != 4:
        print(__doc__)
        return 2
    dspreset = Path(sys.argv[1]).resolve()
    out = Path(sys.argv[2])
    display = sys.argv[3]
    here = Path(__file__).resolve().parent
    state = (here / "decent-default-state.bin").read_bytes()
    # Locate the preset XML chunk: u32le xml_len at offset 32, XML at 36.
    xml_len = int.from_bytes(state[32:36], "little")
    xml = state[36:36 + xml_len].decode()
    pack = dspreset.read_text()
    m = re.search(r"<groups[\s>].*?</groups>|<groups\s*/>", pack, re.S)
    if not m:
        print(f"error: no <groups> element in {dspreset}", file=sys.stderr)
        return 1
    groups = m.group(0)
    base = dspreset.parent
    def absolutize(match):
        path = match.group(1)
        if path.startswith("/") or path.startswith("~"):
            return match.group(0)
        return f'path="{base}/{path}"'
    groups = re.sub(r'path="([^"]+)"', absolutize, groups)
    new_xml = xml.replace('_samplePath=""', f'_samplePath="{dspreset}"')
    new_xml = new_xml.replace(
        '_presetName="Decent Sampler 1.48.0 (VST3)"',
        f'_presetName="{display}"',
    )
    if "<groups/>" in new_xml:
        new_xml = new_xml.replace("<groups/>", groups)
    else:
        new_xml = re.sub(r"<groups[\s>].*?</groups>|<groups\s*/>", groups.replace("\\", "\\\\"), new_xml, count=1, flags=re.S)
    blob = bytearray(state)
    total_chunk = int.from_bytes(state[20:24], "little")
    payload = total_chunk - xml_len + len(new_xml.encode())
    blob[20:24] = payload.to_bytes(4, "little")
    blob[32:36] = len(new_xml.encode()).to_bytes(4, "little")
    data = bytes(blob[:36]) + new_xml.encode() + bytes(state[36 + xml_len:])
    out.write_bytes(data)
    print(f"{out}: {len(data)} bytes (xml {len(new_xml.encode())}) from {dspreset}")
    return 0

if __name__ == "__main__":
    sys.exit(main())