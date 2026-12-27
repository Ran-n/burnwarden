#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/20 00:08:59.517177
Revised: 2026/12/22 11:55:30.809848

Writes assets/credits/licenses.txt: the license texts of every library in the Windows program, which
Settings > About's "Third-party licences" opens in the user's text editor.

Run from anywhere after `cargo update` or a new dependency: `python packaging/credits/render.py`.
`--check` writes nothing and fails when the file is out of date (CI runs it).
A line that starts with `# ` is a heading, `= ` names the libraries under it; the rest is license text, as
its authors laid it out.
"""

import argparse
import json
import logging
import re
import subprocess
import sys
import textwrap
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUTPUT = ROOT / "assets" / "credits" / "licenses.txt"
TARGET = "x86_64-pc-windows-msvc"
LICENSE_FILE = re.compile(r"(?i)^(licen[sc]e|copying|unlicense|notice|copyright)")
# With a choice between licenses, the first of these a crate offers is the one used.
PREFERRED = ("MIT", "Apache-2.0", "BSD-3-Clause", "Zlib", "ISC", "0BSD", "CC0-1.0", "Unlicense")
# The lists of libraries are wrapped to this many characters.
LIST_WIDTH = 100
# Authors are credited by name and year; their e-mail addresses stay out of the app and the repository.
EMAIL = re.compile(r"\s*[<(]?[\w.+-]+@[\w.-]+\w[>)]?")
# A full commit hash, cut to the length git itself shortens to.
COMMIT = re.compile(r"\b([0-9a-f]{12})[0-9a-f]{28}\b")

log = logging.getLogger("credits")


def run_cargo(*arguments: str) -> str:
    """What `cargo` prints, from the repository's root."""
    result = subprocess.run(["cargo", *arguments], cwd=ROOT, capture_output=True, check=True)
    return result.stdout.decode("utf-8")


def shipped_packages() -> list[dict]:
    """The third-party packages compiled into the Windows program, by name."""
    tree = run_cargo("tree", "-p", "burnwarden", "--target", TARGET, "-e", "normal", "--prefix", "none", "--locked")
    shipped = {tuple(line.split()[:2]) for line in tree.splitlines() if line.strip()}
    metadata = json.loads(run_cargo("metadata", "--format-version", "1", "--locked"))
    packages = [
        package
        for package in metadata["packages"]
        if package["source"] and (package["name"], f"v{package['version']}") in shipped
    ]
    return sorted(packages, key=lambda package: (package["name"].lower(), package["version"]))


def chosen_license(expression: str) -> str:
    """The license used: all of `A AND B`, one of `A OR B` (the older `A/B` means the same)."""
    expression = re.sub(r"\s*/\s*", " OR ", expression)
    options = expression.split(" OR ")
    if " AND " in expression or len(options) == 1:
        return expression
    return next((name for name in PREFERRED if name in options), options[0])


def license_files(package: dict, chosen: str) -> list[Path]:
    """The files with the chosen license's text; every license file when none is named after it."""
    folder = Path(package["manifest_path"]).parent
    files = sorted((path for path in folder.iterdir() if path.is_file() and LICENSE_FILE.match(path.name)), key=str)
    # Some keep the texts their license file points to in a folder of their own.
    files += sorted(path for name in (".licenses", "licenses", "LICENSES") for path in (folder / name).glob("*"))
    short = chosen.split("-")[0].lower()
    named = [path for path in files if short in path.name.lower()]
    notices = [path for path in files if path.name.lower().startswith("notice")]
    return sorted({*named, *notices}, key=str) if named and " AND " not in chosen else files


def plain(text: str) -> list[str]:
    """The text's own lines, without addresses, full commit hashes or blank lines around it."""
    text = COMMIT.sub(r"\1", EMAIL.sub("", text.replace("\ufeff", "")))
    lines = [line.expandtabs(4).rstrip() for line in text.strip("\r\n").splitlines()]
    # Never mistaken for a heading or a list of libraries.
    return [f" {line}" if line.startswith(("# ", "= ")) else line for line in lines]


def canonical_texts(packages: list[dict]) -> dict[str, str]:
    """A text for each license, for the packages that ship none: the one most packages use."""
    counts: dict[str, dict[str, int]] = defaultdict(lambda: defaultdict(int))
    for package in packages:
        chosen = chosen_license(package["license"] or "")
        for path in license_files(package, chosen)[:1]:
            text = path.read_text("utf-8", "replace")
            # A copyright line is another package's own: it isn't lent to one without.
            body = "\n".join(line for line in text.splitlines() if not re.match(r"(?i)\s*copyright \(c\) ", line))
            counts[chosen][body] += 1
    return {name: max(sorted(texts), key=lambda text: texts[text]) for name, texts in counts.items()}


def own_text(package: dict, chosen: str, canonical: dict[str, str]) -> list[str]:
    """The package's license text in lines; a common one under its authors' names when it ships none."""
    files = license_files(package, chosen)
    if files:
        return plain("\n\n".join(path.read_text("utf-8", "replace") for path in files))
    if chosen not in canonical:
        message = f"{package['name']} ships no license text, and no other package has {chosen}"
        raise LookupError(message)
    authors = EMAIL.sub("", ", ".join(package["authors"])) or f"the {package['name']} authors"
    return [f"Copyright (c) {authors}", "", *plain(canonical[chosen])]


def bundled_assets(packages: list[dict]) -> list[tuple[str, str, list[str]]]:
    """Artwork inside a package under a license of its own: the Lucide icons of the UI kit."""
    kit = next(package for package in packages if package["name"] == "gpui-kit-assets")
    text = (Path(kit["manifest_path"]).parent / "LICENSE-LUCIDE").read_text("utf-8")
    return [("ISC", "Lucide icons", plain(text))]


def render(packages: list[dict]) -> str:
    """The whole file: one block per distinct text, with the libraries that share it."""
    canonical = canonical_texts(packages)
    # Texts that differ only in where their lines break are one, shown as the first one breaks them.
    blocks: dict[tuple[str, str], list[str]] = defaultdict(list)
    texts: dict[tuple[str, str], list[str]] = {}

    def add(name: str, lines: list[str], user: str) -> None:
        key = (name, " ".join(" ".join(lines).split()))
        texts.setdefault(key, lines)
        blocks[key].append(user)

    for name, title, lines in bundled_assets(packages):
        add(name, lines, title)
    for package in packages:
        chosen = chosen_license(package["license"] or "")
        add(chosen, own_text(package, chosen, canonical), f"{package['name']} {package['version']}")
    # The most shared licenses first.
    ordered = sorted(blocks.items(), key=lambda block: (-len(block[1]), block[1][0].lower()))
    output = []
    for key, users in ordered:
        output.append(f"# {key[0]}")
        # A name stays on the line of its version.
        listed = ", ".join(users).replace(", ", ",\n").replace(" ", "\u00a0").replace("\n", " ")
        output += [
            f"= {line}".replace("\u00a0", " ") for line in textwrap.wrap(listed, LIST_WIDTH, break_on_hyphens=False)
        ]
        output += ["", *texts[key], "", ""]
    return "\n".join(output).rstrip("\n") + "\n"


def is_current(path: Path, text: str) -> bool:
    return path.is_file() and path.read_text("utf-8") == text


def main() -> int:
    logging.basicConfig(level=logging.INFO, format="%(levelname)s %(message)s")
    parser = argparse.ArgumentParser(description="Collect the license texts of the shipped libraries.")
    parser.add_argument("--check", action="store_true", help="fail when the file is out of date; write nothing")
    arguments = parser.parse_args()
    packages = shipped_packages()
    text = render(packages)
    if arguments.check:
        if is_current(OUTPUT, text):
            log.info("the credits are up to date (%d libraries)", len(packages))
            return 0
        log.error("the credits are out of date: run python packaging/credits/render.py")
        return 1
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(text, "utf-8", newline="\n")
    log.info("%d libraries, %d lines written", len(packages), text.count("\n"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
