# Architecture

Lane 4 (io-lanes): pure contract, zero dependencies, clock as an
explicit `now: u64` parameter.

```
   LeaseTable (deterministic reclaim; incident-27 structural fix)
        |                     |
   JobSpec  ------------->  JobResult
   (argv+env+artifacts)     (exit code + ADDRESSES)
        |____________________|
                 |
      transport: eventbusd topics (January)
                 |
   fleet-daemon: hosting01 farm + workstation agents
```

- The contract crate never performs IO: `now` and network enter at the
  daemon boundary.
- Leases protect estate.yml-class registry writes; jobs protect
  hosting01-class compute; both serialize through the same table type.
- `fleet-daemon` (separate crate, same reservation wave) is the tenant
  contract for hosting01's 32-thread envelope; it must not breach the
  docker01 neighbor's memory budget (ADR-0039).
