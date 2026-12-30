#!/usr/bin/env python3
"""Write THIRD-PARTY-LICENSES.txt: every crate in Cargo.lock other than xLinus
itself, with its licence field and the licence files it ships, read from the
local cargo registry (run `cargo fetch` first). Offline; no network."""
import glob, os, re, sys

root = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
lock = open(os.path.join(root, "Cargo.lock")).read()
pkgs = re.findall(r'\[\[package\]\]\nname = "([^"]+)"\nversion = "([^"]+)"', lock)
registry = os.path.expanduser("~/.cargo/registry/src")
out = ["Third-party software in xLinus",
       "==============================",
       "",
       "The game's builds (native and WebAssembly) include these Rust crates.",
       "Each is listed with its licence and the licence files it ships.",
       "The avatar maker (avatars/) uses none of them.",
       ""]
missing = []
for name, version in sorted(pkgs):
    if name == "xlinus":
        continue
    dirs = glob.glob(os.path.join(registry, "*", f"{name}-{version}"))
    if not dirs:
        missing.append(f"{name} {version}")
        continue
    d = dirs[0]
    toml = open(os.path.join(d, "Cargo.toml"), errors="replace").read()
    lic = re.search(r'^license\s*=\s*"([^"]+)"', toml, re.M)
    lic = lic.group(1) if lic else "(see licence files)"
    out += ["-" * 72, f"{name} {version}: {lic}", "-" * 72, ""]
    files = sorted(f for f in os.listdir(d) if re.match(r"(?i)(licen[cs]e|copying|notice)", f))
    for f in files:
        path = os.path.join(d, f)
        if os.path.isfile(path):
            out += [f"[{f}]", open(path, errors="replace").read().rstrip(), ""]
    if not files:
        out += [f"(no licence file shipped; licence: {lic})", ""]
if missing:
    sys.exit("not in the local registry (run cargo fetch): " + ", ".join(missing))
open(os.path.join(root, "THIRD-PARTY-LICENSES.txt"), "w").write("\n".join(out) + "\n")
print(f"THIRD-PARTY-LICENSES.txt: {len(pkgs) - 1} crates")
