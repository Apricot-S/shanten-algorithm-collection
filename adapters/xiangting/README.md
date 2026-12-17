# xiangting Adapter

This crate adapts `xiangting` to the shared benchmark harness.

## Upstream and pinned version

- Source: <https://github.com/Apricot-S/xiangting>
- Version: 7.0.0

## License

MIT License. See the workspace `THIRD-PARTY-NOTICES.md`.

## Adapter configuration

- Four-player rules: `PlayerCount::Four`
- General-form replacement number: `calculate_replacement_number(hand, PlayerCount::Four)?.standard`

## Calculation scope

The adapter uses only the general-form result. For 13 or 14 concealed tiles,
the upstream function also calculates Seven Pairs and Thirteen Orphans,
so benchmark timings include that work.

## Validation

The public API validates the hand and requires 3m + 1 or 3m + 2 concealed tiles.

## Result meaning

The adapter subtracts one from the general-form replacement number to obtain
the shanten number. The shared correctness suite skips only `incomplete_hand`
because the upstream API rejects the six-tile hand `234p567s` with `InvalidTileCount(6)`.
