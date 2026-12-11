# Local dependency patch

Source: crates.io citationberg 0.7.0, original VCS provenance in `.cargo_vcs_info.json`.
Original MIT/Apache licenses and NOTICE are preserved.
Only functional change: Cargo.toml quick-xml 0.38.1 → =0.42.0.
Reason: RUSTSEC-2026-0194 and RUSTSEC-2026-0195; see ADR 0005.
Remove this override when upstream publishes a compatible secure dependency update,
after the same XML and bibliography goldens pass. Do not edit vendored source casually.
