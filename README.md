# shanten-algorithm-collection

A Rust workspace for testing and benchmarking algorithms that calculate the shanten number (向聴数).

The shared correctness suite targets the general hand form: up to four melds and one pair. Seven Pairs (Chiitoitsu, 七対子) and Thirteen Orphans (Kokushi Musou, 国士無双) are outside that scope.

## Scope

The workspace provides:

- a shared `ShantenCalculator` interface
- correctness tests covering corner cases such as hands with insufficient isolated tiles
- four fixed-seed, 10,000-hand benchmark datasets

This project uses the definition of the shanten number presented in [結局のところ，麻雀における向聴数とは数学的かつ構成的にどう定義されるのか？ #数学 - Qiita](https://qiita.com/Cryolite/items/40908d0bce2bac310717).

## Correctness and known limitations

The exact implementations call `common::shanten_tests!(Type)` and must pass every shared case without `#[ignore]`.

The historical decomposition variants preserve their source algorithms. Their known failures are retained as reason-bearing ignored cases selected through reason strings. They cover these test ID groups:

- `test_shanten_waiting_for_the_5th_tile_*`
- selected `test_shanten_2_isolated_4_tiles_*` cases
- `test_shanten_4_honors_*`
- `test_shanten_lack_isolated_tile_*`

`decomp`, `decomp_pruned`, and `decomp_ara` also ignore `test_shanten_incomplete_hand_4_melds_without_a_pair`; `decomp_kobayashi` passes that case.

The [xiangting adapter](adapters/xiangting/README.md) runs the shared suite using
the general-form result from version 7.0.0. It skips only the incomplete-hand
case because the upstream API rejects the six-tile input `234p567s`.

## Tests and benchmarks

Replace `your_algorithm` with the package you are adding or modifying.

```sh
cargo clippy --package your_algorithm --all-targets --all-features
cargo test --package your_algorithm
cargo bench --package your_algorithm --features benchmark
```

The benchmark groups are `normal`, `half_flush`, `full_flush`, and `thirteen_orphans`.
Each reported benchmark iteration processes 10,000 hands, so divide the reported duration by 10,000 to obtain the average calculation time per hand.

## Adding an implementation

See [algorithms/dummy](algorithms/dummy) for a minimal reference implementation.

Implementations maintained or ported in this repository belong under `algorithms/`.
Adapters for upstream Rust crates belong under `adapters/`. Their package names use the `sac_` prefix to distinguish them from the upstream crates.

1. Create a library crate under `algorithms/` and add it to the workspace members.
2. Inherit workspace package fields and lints in its `Cargo.toml`.
3. Expose the calculator type and implement `common::ShantenCalculator`; keep algorithm-specific helpers private.
4. Add `common::shanten_tests!(YourCalculator)` when the implementation claims exactness.
5. Use `common::shanten_benches!(YourCalculator)` to expose all four benchmark groups.
6. Use the [algorithm README template](algorithms/README_TEMPLATE.md) to document the
   core idea, correctness, complexity, known constraints, origin, and license.
7. Record third-party code or dependencies in `THIRD-PARTY-NOTICES.md` as appropriate.

## License

Copyright (c) Apricot S. All rights reserved.

Licensed under the [MIT No Attribution license](LICENSE).
