#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/20 00:08:59.517177
Revised: 2026/12/22 11:55:30.809848

Writes assets/credits/licenses.txt: the license texts of every library in the Windows program, and
assets/credits/license.txt: the app's own license, both shown in Settings > About's "Read the licence"
fold (the app's own first, the libraries' under "Third-party licences").

Run from anywhere after `cargo update` or a new dependency: `python packaging/credits/render.py`.
`--check` writes nothing and fails when a file is out of date (CI runs it).
A line that starts with `# ` is a heading, `= ` names the libraries under it; the rest is license text,
wrapped here to the window's narrowest width, since the app draws it line by line.
"""

import argparse
import json
import logging
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUTPUT = ROOT / "assets" / "credits" / "licenses.txt"
OWN_OUTPUT = ROOT / "assets" / "credits" / "license.txt"
OWN_LICENSE = ROOT / "LICENSE"
# The file header block (lines starting with "#") and the license's ruled lines carry nothing to read.
RULE = re.compile(r"^[\s─━=_-]+$")
# A section title of the license: a short line in capitals.
SECTION = re.compile(r"^[A-Z0-9][A-Z0-9 ,.'()&/-]{2,40}$")
TARGET = "x86_64-pc-windows-msvc"
LICENSE_FILE = re.compile(r"(?i)^(licen[sc]e|copying|unlicense|notice|copyright)")
# With a choice between licenses, the first of these a crate offers is the one used.
PREFERRED = ("MIT", "Apache-2.0", "BSD-3-Clause", "Zlib", "ISC", "0BSD", "CC0-1.0", "Unlicense")
LIST_ITEM = re.compile(r"^\s*([*•-]|\(?[0-9a-zA-Z]{1,3}[.)])\s")
# Widths in hundredths of the text size, rounded up from Segoe UI's; the line fits the smallest window.
LINE_WIDTH = 3250
NARROW, USUAL, CAPITAL, WIDE = 32, 57, 70, 92
SHORT_LINE = 50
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


def char_width(char: str) -> int:
    """About how wide a character is drawn."""
    if char in " .,;:'|!()[]ijlftIr-/":
        return NARROW
    if char in "mwMW@—":
        return WIDE
    return CAPITAL if char.isupper() or not char.isascii() else USUAL


def wrap(paragraph: str) -> list[str]:
    """The paragraph in lines no wider than the window; a longer word gets lines of its own."""
    lines, line, width = [], "", 0
    for word in paragraph.split():
        word_width = sum(map(char_width, word))
        if line and width + NARROW + word_width > LINE_WIDTH:
            lines.append(line)
            line, width = "", 0
        while word_width > LINE_WIDTH:
            fitting = LINE_WIDTH // WIDE
            lines.append(word[:fitting])
            word = word[fitting:]
            word_width = sum(map(char_width, word))
        line, width = (f"{line} {word}", width + NARROW + word_width) if line else (word, word_width)
    return [*lines, line] if line else lines


def reflow(text: str) -> list[str]:
    """The text's paragraphs joined and wrapped anew; titles, lists and blank lines keep their place."""
    text = COMMIT.sub(r"\1", EMAIL.sub("", text))
    lines: list[str] = []
    paragraph = ""
    previous = ""
    for raw in [*text.replace("\ufeff", "").splitlines(), ""]:
        # A short line ends its paragraph, unless the next one goes on mid-sentence.
        is_ended = len(previous.strip()) < SHORT_LINE and not raw.strip()[:1].islower()
        is_new = not raw.strip() or LIST_ITEM.match(raw) or is_ended
        if is_new and paragraph:
            lines += wrap(paragraph)
            paragraph = ""
        if not raw.strip() and lines and lines[-1]:
            lines.append("")
        paragraph = f"{paragraph} {raw.strip()}".strip()
        previous = raw
    while lines and not lines[-1]:
        lines.pop()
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
        return reflow("\n\n".join(path.read_text("utf-8", "replace") for path in files))
    if chosen not in canonical:
        message = f"{package['name']} ships no license text, and no other package has {chosen}"
        raise LookupError(message)
    authors = EMAIL.sub("", ", ".join(package["authors"])) or f"the {package['name']} authors"
    return [*wrap(f"Copyright (c) {authors}"), "", *reflow(canonical[chosen])]


def bundled_assets(packages: list[dict]) -> list[tuple[str, str, list[str]]]:
    """Artwork inside a package under a license of its own: the Lucide icons of the UI kit."""
    kit = next(package for package in packages if package["name"] == "gpui-kit-assets")
    text = (Path(kit["manifest_path"]).parent / "LICENSE-LUCIDE").read_text("utf-8")
    return [("ISC", "Lucide icons", reflow(text))]


def render(packages: list[dict]) -> str:
    """The whole file: one block per distinct text, with the libraries that share it."""
    canonical = canonical_texts(packages)
    blocks: dict[tuple[str, tuple[str, ...]], list[str]] = defaultdict(list)
    for name, title, lines in bundled_assets(packages):
        blocks[name, tuple(lines)].append(title)
    for package in packages:
        chosen = chosen_license(package["license"] or "")
        blocks[chosen, tuple(own_text(package, chosen, canonical))].append(f"{package['name']} {package['version']}")
    # The most shared licenses first.
    ordered = sorted(blocks.items(), key=lambda block: (-len(block[1]), block[1][0].lower()))
    output = []
    for (name, lines), users in ordered:
        output += [f"# {line}" for line in wrap(name)]
        output += [f"= {line}" for line in wrap(", ".join(users))]
        output += ["", *lines, "", ""]
    return "\n".join(output).rstrip("\n") + "\n"


def own_license() -> str:
    """The app's own license, wrapped like the others, its title and section names as headings."""
    raw = [line for line in OWN_LICENSE.read_text("utf-8").splitlines() if not line.startswith("#")]
    text = "\n".join("" if RULE.match(line) else line for line in raw).strip()
    lines = reflow(text)
    title = [f"# {line}" for line in lines[:2]]
    body = [f"# {line}" if SECTION.match(line) else line for line in lines[2:]]
    return "\n".join([*title, *body]).rstrip("\n") + "\n"


def is_current(path: Path, text: str) -> bool:
    return path.is_file() and path.read_text("utf-8") == text


def main() -> int:
    logging.basicConfig(level=logging.INFO, format="%(levelname)s %(message)s")
    parser = argparse.ArgumentParser(description="Collect the license texts of the shipped libraries.")
    parser.add_argument("--check", action="store_true", help="fail when the file is out of date; write nothing")
    arguments = parser.parse_args()
    packages = shipped_packages()
    text = render(packages)
    own = own_license()
    if arguments.check:
        if is_current(OUTPUT, text) and is_current(OWN_OUTPUT, own):
            log.info("the credits are up to date (%d libraries)", len(packages))
            return 0
        log.error("the credits are out of date: run python packaging/credits/render.py")
        return 1
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(text, "utf-8", newline="\n")
    OWN_OUTPUT.write_text(own, "utf-8", newline="\n")
    log.info("%d libraries, %d lines written", len(packages), text.count("\n"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
