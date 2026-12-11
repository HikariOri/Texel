"""Audit locked packages. Network requests require the explicit --online switch."""
import importlib.metadata as metadata
import json
import os
from pathlib import Path
import re
import sys
import tomllib
import urllib.request

packages = {}
registry = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo")) / "registry/src"
for lock in (Path("Cargo.lock"),):
    for item in tomllib.loads(lock.read_text())["package"]:
        if not item.get("source", "").startswith("registry+"):
            continue
        key = ("crates.io", item["name"], item["version"])
        manifests = list(registry.glob(f"*/{item['name']}-{item['version']}/Cargo.toml"))
        license_id = None
        if manifests:
            license_id = tomllib.loads(manifests[0].read_text(encoding="utf-8"))["package"].get("license")
        packages[key] = {"license": license_id, "checksum": item.get("checksum")}
for name, version in re.findall(r"^([\w-]+)==([^ ;\\\r\n]+)", Path("workers/python/requirements.lock").read_text(), re.M):
    try:
        info = metadata.metadata(name)
        license_id = info.get("License-Expression") or info.get("License")
        if not license_id:
            license_id = "; ".join(c for c in info.get_all("Classifier", []) if c.startswith("License ::")) or None
        if license_id and len(license_id) > 150:
            license_id = "See installed package license text"
    except metadata.PackageNotFoundError:
        license_id = None
    packages[("PyPI", name, version)] = {"license": license_id}
for manifest in Path("node_modules/.pnpm").glob("*/node_modules/**/package.json"):
    if "node_modules" not in manifest.parts or "test" in manifest.parts:
        continue
    try:
        item = json.loads(manifest.read_text(encoding="utf-8"))
        if item.get("name") and item.get("version"):
            packages[("npm", item["name"], item["version"])] = {"license": item.get("license")}
    except (ValueError, OSError):
        continue
keys = sorted(packages)
packages[("local-patch", "citationberg", "0.7.0")] = {
    "license": "MIT OR Apache-2.0", "source": "vendor/citationberg/TEXEL-PATCH.md"
}
keys = sorted(packages)
report = {"date": "2026-12-10", "source": "https://api.osv.dev/v1/querybatch", "online": "--online" in sys.argv,
          "packages": [{"ecosystem": e, "name": n, "version": v, **packages[(e,n,v)]} for e,n,v in keys]}
if report["online"]:
    for package in report["packages"]:
        if not package["license"] and package["ecosystem"] == "PyPI":
            url = f"https://pypi.org/pypi/{package['name']}/{package['version']}/json"
            with urllib.request.urlopen(url, timeout=30) as response:
                info = json.load(response)["info"]
            package["license"] = info.get("license_expression") or info.get("license") or "; ".join(
                c for c in info.get("classifiers", []) if c.startswith("License ::")) or None
            package["license_source"] = url
    queried = [p for p in report["packages"] if p["ecosystem"] != "local-patch"]
    queries = [{"package": {"ecosystem":p['ecosystem'], "name":p['name']}, "version":p['version']} for p in queried]
    request = urllib.request.Request(report["source"], data=json.dumps({"queries":queries}).encode(),
                                     headers={"Content-Type":"application/json"})
    with urllib.request.urlopen(request, timeout=60) as response:
        results = json.load(response)["results"]
    for package, result in zip(queried, results, strict=True):
        package["advisories"] = [v["id"] for v in result.get("vulns", [])]
Path("docs/milestones/m0/dependencies.json").write_text(json.dumps(report, ensure_ascii=False, indent=2)+"\n", encoding="utf-8")
print(json.dumps({"packages":len(keys), "unknown_license":sum(not p["license"] for p in report["packages"]),
                  "advisories":[{k:p[k] for k in ("name","version","advisories")} for p in report["packages"] if p.get("advisories")]}))
