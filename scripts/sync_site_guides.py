"""Sync translated guide bodies from the matching manual. Run with --check in CI."""
import argparse
from pathlib import Path
import tomllib

ROOT = Path(__file__).resolve().parents[1]
SECTIONS = {
    "ch-quickstart": ("01-quickstart",),
    "ch-config": ("02-project", "09-publication"),
    "ch-writing": ("03-writing",),
    "ch-notebooks": ("04-notebooks",),
    "ch-graph-search": ("05-graph-search",),
    "ch-themes-math": ("07-output-themes",),
    "ch-cli-diagnostics": ("06-cli", "08-diagnostics"),
}
LANGUAGES = {"guide": "简体中文", "guide-en": "English", "guide-ja": "日本語"}


def manual_body(path):
    header, nav, body = path.read_text(encoding="utf-8").split("\n\n", 2)
    if not header.startswith("# ") or "简体中文" not in nav:
        raise ValueError(f"Expected title and language navigation in {path.name}")
    return body.rstrip()


def chapters(lang):
    book = f"guide-{lang}"
    folder = ROOT / "site" / book
    manual = ROOT / "docs/manual" / lang
    manifest = tomllib.loads((folder / "book.toml").read_text(encoding="utf-8"))
    for part in manifest["parts"]:
        for entry in part["chapters"]:
            key = entry["id"]
            if key == "ch-overview":  # Curated introduction with links to the demo.
                continue
            nav = " · ".join(
                label if other == book else f'@ref({other}::{key}, text="{label}")'
                for other, label in LANGUAGES.items()
            )
            paragraphs = ["# " + entry["title"], nav]
            if key == "ch-notebooks":
                label = "Open the notebook example" if lang == "en" else "Notebook の実例を開く"
                paragraphs.append(f'@ref(notes::sec-ftc, text="{label}")')
            paragraphs.extend(manual_body(manual / f"{name}.md") for name in SECTIONS[key])
            if key == "ch-writing":
                title = "Traveling sine wave" if lang == "en" else "正弦波の伝播"
                paragraphs.append(
                    '::: embed {#fig-wave type="video" src="../../assets/wave.webm" '
                    f'poster="../../assets/cover.png" title="{title}" width="80%"}}\n:::'
                )
            target = folder / "chapters" / (key.removeprefix("ch-") + ".md")
            if target.resolve() != target or target.relative_to(folder).as_posix() != entry["source"]:
                raise ValueError(f"Unexpected guide path for {book}/{key}")
            yield target, "\n\n".join(paragraphs) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Report drift without changing files")
    args = parser.parse_args()
    changed = False
    for lang in ("en", "ja"):
        for path, text in chapters(lang):
            if path.exists() and path.read_text(encoding="utf-8") == text:
                continue
            changed = True
            print(path.relative_to(ROOT).as_posix())
            if not args.check:
                path.write_text(text, encoding="utf-8", newline="\n")
    return int(args.check and changed)


if __name__ == "__main__":
    raise SystemExit(main())
