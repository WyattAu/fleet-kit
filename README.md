# fleet-kit

The WyattAu estate's fleet control-plane contract (ADR-0039).

- **Leases**: registry-write leases with deterministic expiry reclaim
  (time is an explicit `now` argument). This is the structural fix for
  incident `inc-manifest-parallel-registration-collision`: two writers
  of `estate.yml`-class files cannot collide while the lease holds.
- **Jobs**: argv + env + artifact addresses + timeout; results are
  addresses, never payloads (offload.log/SCP semantics).
- **Transport**: arrives with eventbusd (January); this crate is the
  pure contract, lane 4, zero dependencies.

Status: typed contract scaffold (0.1.0-dev). Consumers per ADR-0040:
`offload-build.sh` cutover, clawdius fleet work, registry-write leases.
Semver per ADR-0041: 0.x, breaking = MINOR.

```sh
make ci   # contract + fmt-check + lint + test + vet
```
