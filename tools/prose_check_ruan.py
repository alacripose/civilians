#!/usr/bin/env python3
"""Run the prose-fundamentals writer and gate for the legal arm contract.

The gate is loaded from the family source tree at run time. This wrapper adds no
rules of its own. It exposes the gate's rewrite path and the gate's scan path.
"""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import pathlib

CANDIDATES = (
    pathlib.Path("/mnt/f/Documents/prose-fundamentals/tools/family_prose_gate.py"),
    pathlib.Path("F:/Documents/prose-fundamentals/tools/family_prose_gate.py"),
)
GATE = next((path for path in CANDIDATES if path.is_file()), CANDIDATES[0])


def load_gate():
    spec = importlib.util.spec_from_file_location("family_prose_gate", GATE)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--rewrite", default="")
    parser.add_argument("--rewrite-prose", default="")
    parser.add_argument("--paths", nargs="*", default=[])
    args = parser.parse_args()
    if not GATE.is_file():
        print(json.dumps({"held": False, "refusal": "prose-gate-absent", "gate": str(GATE)}))
        return 2
    module = load_gate()
    digest = "blake3:" + module.blake3(GATE.read_bytes()).hexdigest()
    if args.rewrite or args.rewrite_prose:
        target = args.rewrite or args.rewrite_prose
        source = pathlib.Path(target)
        if not source.is_file():
            print(json.dumps({"held": False, "refusal": "rewrite-target-absent", "path": str(source)}))
            return 2
        text = source.read_text(encoding="utf-8")
        if args.rewrite_prose:
            parts = text.split("```")
            prose_changed = False
            for index in range(0, len(parts), 2):
                result = module.rewrite(parts[index])
                prose_changed = prose_changed or result["changed"]
                parts[index] = result["after"]
            after = "```".join(parts)
            changed = prose_changed
            fenced_kept = True
        else:
            result = module.rewrite(text)
            after = result["after"]
            changed = result["changed"]
            fenced_kept = False
        print(json.dumps({"held": True, "gate": str(GATE), "gate_digest": digest,
                          "target": str(source), "changed": changed,
                          "fenced_spans_kept": fenced_kept,
                          "after": after}, indent=2))
        return 0
    paths = [pathlib.Path(name) for name in args.paths]
    present = [path for path in paths if path.is_file()]
    unreadable = [str(path) for path in paths if not path.is_file()]
    hits, seen = module.scan(present)
    report = {"state": "pass" if not hits else "refused", "gate": str(GATE), "gate_digest": digest,
              "prose_files": len(present), "prose_strings": seen, "unreadable": unreadable,
              "findings": len(hits), "sample": hits[:40]}
    print(json.dumps(report, indent=2))
    return 0 if not hits else 1


if __name__ == "__main__":
    raise SystemExit(main())
