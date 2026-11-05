# Third-Party Provenance

Original project code is dual-licensed under `MIT OR Apache-2.0`
([LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE)).

## Runtime and Build Dependencies

By default, the starter `rust-template` library and `rust-template-cli` binary
depend only on the Rust standard library (`std`) and contain no third-party
source code or bundled assets.

When adding third-party crates or assets in downstream projects:

1. Verify permissive licensing with `cargo deny check licenses bans sources`
   ([deny.toml](deny.toml)).
1. Check security advisories with `cargo audit`.
1. Record any bundled third-party notices here and in the delivery package's
   `THIRD_PARTY_NOTICES.txt`.
