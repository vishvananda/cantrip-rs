# Source producer integration regressions

This separate workspace preserves the backend regression tests extracted from
MTGish. The test adapter invokes the pinned producer's export boundary before
calling the standalone generator. Source-only suites remain in MTGish; mixed
historical regressions are retained here as cross-component checks.
The Cargo integration target loads the `cantrip_*.rs` modules. Named probes
lower only their requested records through the same producer boundary.

The normal generator has no Source dependency. Only this integration workspace
fetches the public Git-pinned lowerer. It never enables its former backend.
Producer crates and this generator retain an unoptimized development profile;
optimizing the large Source Serde implementations makes cold test builds costly
without improving the production generator, which never includes them.

Run with the fixture data in Cargo's checkout of the pinned dependency:

```sh
RUST_MIN_STACK=67108864 cargo test --locked --manifest-path tools/oracle-codegen/source-tests/Cargo.toml
```

Set `MTGISH_SOURCE_ROOT` to use a matching local checkout. The build uses the
pinned Cargo checkout if the optional path points to another revision.
Update the Git pin and golden evidence together when adopting a producer change.
Ignored native
compile/runtime cases still require explicit `MTGISH_CANTRIP_DIR` and a separate
native target; they do not silently use an arbitrary neighboring clone.

Current producer pin: `4bc60a4f6628b62c266fa503405220c6190f88ca` (Grammar 0.18.0 / model 0.16.0 / contract 0.16.1 / schema 239).
CI uses the same revision check before reading its fixture corpus.
