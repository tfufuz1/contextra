"""Workspace-Metadaten, Pfad-Sanitisierung, Bench-/Loom-/Fuzz-Inventar."""

from __future__ import annotations

import json
import os
import re
import shutil
import subprocess
from pathlib import Path
from typing import Optional

from .hardware import read_text


E2E_CRATE = "contextra-e2e"
E2E_BIN_CMD = ["cargo", "build", "--release", "-p", "contextra-cli", "--bin", "contextra", "--locked"]


def e2e_bin_path(target_dir: Path) -> Path:
    """Von E2E_BIN_CMD erzeugtes Binary; die e2e-Tests erhalten den Pfad ueber CONTEXTRA_BIN."""
    return Path(target_dir) / "release" / ("contextra.exe" if os.name == "nt" else "contextra")


def short_crate_name(name: str) -> str:
    """Kuerzt 'contextra-store' -> 'store', belaesst 'contextra' unveraendert."""
    return name.removeprefix("contextra-") or name


def sanitize_paths(text: str, root: Path, home: Optional[Path] = None) -> str:
    """Ersetzt absolute Repo- und Home-Pfade durch neutrale Platzhalter (<REPO>, <HOME>)."""
    if not text:
        return text
    h = home or Path.home()
    pairs = []
    for raw_path, token in (
        (str(root.resolve()), "<REPO>"),
        (str(root), "<REPO>"),
        (str(h.resolve()), "<HOME>"),
        (str(h), "<HOME>"),
    ):
        if raw_path and raw_path != "/":
            pairs.append((raw_path, token))
    seen: set[str] = set()
    for raw_path, token in sorted(pairs, key=lambda kv: -len(kv[0])):
        if raw_path in seen:
            continue
        seen.add(raw_path)
        text = text.replace(raw_path, token)
    return text


def toolchain_pin(root: Path) -> str:
    m = re.search(r'channel\s*=\s*"([^"]+)"', read_text(root / "rust-toolchain.toml"))
    return m.group(1) if m else "stable"


def cargo_version_matches_pin(cargo_v: str, pin: str) -> bool:
    """True, wenn `cargo -V` exakt die im Pin genannte Version meldet.

    Nicht-numerische Pins (z. B. `stable`) lassen sich nicht vergleichen und gelten als passend;
    das ist der einzige Fall, in dem die Prüfung nichts garantiert (siehe Bericht, Befund B-1).
    """
    if not re.fullmatch(r"\d+\.\d+(\.\d+)?", pin):
        return True
    m = re.match(r"cargo (\d+\.\d+\.\d+)", cargo_v.strip())
    if not m:
        return False
    want = pin if pin.count(".") == 2 else pin + ".0"
    return m.group(1) == want


def add_cargo_to_path(env: dict[str, str]) -> None:
    cb = str(Path.home() / ".cargo" / "bin")
    parts = env.get("PATH", "").split(":")
    if cb not in parts:
        env["PATH"] = f"{cb}:{env.get('PATH', '')}" if env.get("PATH") else cb


def ensure_local_toolchain(root: Path, env: dict[str, str]) -> tuple[bool, str]:
    """Prueft zuerst lokal cargo/rustc, ohne unnoetigen Netzwerkaufruf."""
    add_cargo_to_path(env)
    pin = toolchain_pin(root)
    if not shutil.which("cargo", path=env.get("PATH")):
        return False, "cargo nicht im PATH"
    try:
        p = subprocess.run(
            ["cargo", "-V"],
            cwd=root,
            env=env,
            capture_output=True,
            text=True,
            timeout=30,
        )
        if p.returncode == 0 and p.stdout.strip():
            if not cargo_version_matches_pin(p.stdout, pin):
                return False, f"cargo-Version passt nicht zum Pin: {p.stdout.strip()} (erwartet {pin})"
            return True, f"{p.stdout.strip()} | Pin {pin}"
        return False, (p.stderr or p.stdout).strip()[:200]
    except (subprocess.SubprocessError, OSError) as exc:
        return False, str(exc)


def load_workspace_metadata(
    root: Path,
    env: dict[str, str],
    timeout: int = 300,
) -> tuple[Optional[dict], str]:
    """Laedt Workspace-Metadaten offline-first via `cargo metadata`."""
    for extra in (["--offline"], []):
        cmd = ["cargo", "metadata", "--no-deps", "--format-version", "1", "--locked"] + extra
        try:
            p = subprocess.run(
                cmd,
                cwd=root,
                env=env,
                capture_output=True,
                text=True,
                timeout=timeout,
            )
        except (subprocess.SubprocessError, OSError) as exc:
            return None, str(exc)
        if p.returncode == 0:
            meta = json.loads(p.stdout)
            members = set(meta["workspace_members"])
            pkgs: dict = {}
            for pkg in meta["packages"]:
                if pkg["id"] in members:
                    pkgs[pkg["name"]] = {
                        "dir": Path(pkg["manifest_path"]).parent,
                        "features": set(pkg["features"]),
                        "targets": [
                            {
                                "name": t["name"],
                                "kind": t["kind"],
                                "req": t.get("required-features") or [],
                                "src": t["src_path"],
                            }
                            for t in pkg["targets"]
                        ],
                    }
            return {"target_dir": Path(meta["target_directory"]), "pkgs": pkgs}, ""
        err = (p.stderr or p.stdout).strip()
        if "--offline" not in extra:
            return None, err[-300:]
    return None, "cargo metadata fehlgeschlagen"


def parse_bench_entries(text: str) -> dict[str, str]:
    ents: dict[str, str] = {}
    for m in re.finditer(r"^\[\[bench\]\]\s*\n(.*?)(?=^\[|\Z)", text, re.M | re.S):
        nm = re.search(r'^\s*name\s*=\s*"([^"]+)"', m.group(1), re.M)
        if nm:
            ents[nm.group(1)] = m.group(1)
    return ents


def classify_bench(pkgdir: Path, target: dict) -> tuple[str, bool]:
    """Liefert (art, braucht_manifest_patch) mit art in {criterion, custom, libtest}."""
    src = read_text(Path(target["src"]))
    ents = parse_bench_entries(read_text(pkgdir / "Cargo.toml"))
    harness_off = (
        target["name"] in ents
        and re.search(r"^\s*harness\s*=\s*false", ents[target["name"]], re.M) is not None
    )
    if "criterion_main!" in src or "criterion_group!" in src or "configure_from_args" in src:
        return "criterion", not harness_off
    return ("custom", False) if harness_off else ("libtest", False)


def required_features(pkg: dict, kinds: tuple[str, ...] = ("test", "bin", "lib")) -> set[str]:
    return {f for t in pkg["targets"] if set(kinds) & set(t["kind"]) for f in (t.get("req") or [])}


def src_files(pkgdir: Path) -> list[Path]:
    d = pkgdir / "src"
    return sorted(d.rglob("*.rs")) if d.is_dir() else []


def unsafe_count(pkgdir: Path) -> int:
    n = 0
    for f in src_files(pkgdir):
        for line in read_text(f).splitlines():
            s = line.strip()
            if s.startswith("//"):
                continue
            n += len(re.findall(r"\bunsafe\b", s))
    return n


def panic_surface(pkgdir: Path) -> dict[str, int]:
    pats = {
        "unwrap": r"\.unwrap\(\)",
        "expect": r"\.expect\(",
        "panic": r"\bpanic!\(",
        "unreachable": r"\bunreachable!\(",
        "todo": r"\b(?:todo|unimplemented)!\(",
    }
    out = {k: 0 for k in pats}
    for f in src_files(pkgdir):
        txt = read_text(f)
        cut = txt.find("#[cfg(test)]")
        if cut >= 0:
            txt = txt[:cut]
        for k, p in pats.items():
            out[k] += len(re.findall(p, txt))
    return out
