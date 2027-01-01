# One panel in Rust, Go and PHP, measured

The Forge, Halogen's demo app, at v0.10.1 in each language: two pages with 10,000 posts, for one user and for 16. The list is 53 KB of JSON, the edit page 44 KB.

- **The application** gets 2 vCPUs (one core) of a GitHub runner. PostgreSQL 19 and k6 share the other 2.
- **PHP** has 8 workers, OPcache and Laravel's caches, on PHP-FPM with nginx and on Octane with FrankenPHP. PHP's JIT is on for FPM and off for Octane. One round with the tracing JIT, and one with 4 workers, stayed within the range of the four. Rust and Go have 8 database connections.
- **Four rounds,** in another order each time. The table has their median.

| List page, 16 users | Pages a second | p50 | Memory at rest | Clean build |
|---|---|---|---|---|
| Rust | 269 | 59 ms | 179 MB | 13 min 18 s |
| Go | 209 | 77 ms | 119 MB | 1 min 42 s |
| PHP, Octane | 31 | 518 ms | 468 MB | 3.5 s |
| PHP, FPM | 25 | 637 ms | 176 MB | 3.5 s |

This is one panel on three frameworks, not a comparison of the languages. Runners are shared machines, and a second run on another processor gave 226, 177, 29 and 22 pages a second. Compare the languages within a run, never across runs.

- `results/` has both runs, [run 2](https://github.com/halogenhq/halogen/actions/runs/53139441752) and [run 3](https://github.com/halogenhq/halogen/actions/runs/53144280886). `python3 summary.py results/run-2.json` prints the medians.
- To measure again, push this branch to a fork. The workflow takes about 50 minutes.
