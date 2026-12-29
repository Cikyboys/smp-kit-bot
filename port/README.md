# SMP Kit Bot — Starling 0.9.3 native port

This branch contains the first native fake-player lifecycle port.

## Commands in source

- `/pvpbot spawn`
- `/pvpbot spawn <count>` (1–8 per invocation; 32 tracked maximum)
- `/pvpbot list`
- `/pvpbot remove`
- `/pvpbot remove all`

The implementation uses Sunrise's real fake-player API
(`ServerHost::fake_player`, `PlayerRef::is_fake`, and
`PlayerRef::remove_fake`) and places each fake beside the issuing player.

## Build identity

The manifest pins Minecraft 26.3 and the exact Sunrise build reported by the
user's Starling log:
`e8f7d1528fd3384287110e52b62f770e0bae0df6`.
The mixin tool revision is inherited from the SDK for that pinned build.

## Package layout

This is a flat Sunrise native package: `sunrise-mod.toml`, `Cargo.toml`,
and Rust source under `src/`. Starling imports this package to
`sunrise-native-mods/` and compiles it from Options > Mods.

## Status

**Source draft only — not yet compiled or runtime-tested.** The APIs above were
checked against the available Starling 0.9.3 source snapshot at
`ds666643431/starling-0.9.3-zh-cn@c0631ca9eb0efa068377fc75fe61a7fcc7578b15`,
but that is not a successful build test of this mod.

This first milestone creates, lists and removes real fake players. The original
datapack's combat/AI routines are not ported yet.
