"""Copy examples/textbook into site/textbook so the official site shows the same demo book.

Usage:
    python scripts/sync_site_demo.py          # copy and delete stale files
    python scripts/sync_site_demo.py --check  # only report differences, exit 1 if any

The project's texel.toml and build outputs (dist, .texel) are not copied.
"""
import argparse
from pathlib import Path
import shutil
import sys

SKIPPED_DIRS = {"dist", ".texel"}
SKIPPED_FILES = {"texel.toml"}


def sources(root: Path) -> dict[str, Path]:
    files = {}
    if not root.is_dir():
        return files
    for path in sorted(root.rglob("*")):
        rel = path.relative_to(root)
        if path.is_file() and rel.parts[0] not in SKIPPED_DIRS and rel.as_posix() not in SKIPPED_FILES:
            files[rel.as_posix()] = path
    return files


def normalized(path: Path) -> bytes:
    return path.read_bytes().replace(b"\r\n", b"\n")


def differences(source: Path, target: Path) -> tuple[list[str], list[str], list[str]]:
    want, have = sources(source), sources(target)
    added = [rel for rel in want if rel not in have]
    changed = [rel for rel in want if rel in have and normalized(want[rel]) != normalized(have[rel])]
    removed = [rel for rel in have if rel not in want]
    return added, changed, removed


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="report differences without writing")
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[1], help="repository root")
    args = parser.parse_args(argv)
    source, target = args.root / "examples/textbook", args.root / "site/textbook"
    if not (source / "book.toml").is_file():
        print(f"error: {source.relative_to(args.root).as_posix()}/book.toml not found", file=sys.stderr)
        return 2
    added, changed, removed = differences(source, target)
    for label, items in (("add", added), ("update", changed), ("remove", removed)):
        for rel in items:
            print(f"{label} site/textbook/{rel}")
    if args.check:
        if added or changed or removed:
            print("site/textbook is out of sync; run python scripts/sync_site_demo.py", file=sys.stderr)
            return 1
        print("site/textbook is in sync")
        return 0
    for rel in added + changed:
        destination = target / rel
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source / rel, destination)
    for rel in removed:
        (target / rel).unlink()
    for directory in sorted((p for p in target.rglob("*") if p.is_dir()), reverse=True):
        if directory.relative_to(target).parts[0] not in SKIPPED_DIRS and not any(directory.iterdir()):
            directory.rmdir()
    print(f"synced {len(added)} added, {len(changed)} updated, {len(removed)} removed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
