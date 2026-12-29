# SMP Kit Bot — Starling 0.9.3 native port

This branch contains the first native fake-player lifecycle port.

## Commands in source

- `/pvpbot spawn`
- `/pvpbot spawn <count>` (1–8 per invocation; 32 tracked maximum)
- `/pvpbot list`
- `/pvpbot remove`
- `/pvpbot remove all`

The implementation uses Sunrise's fake-player API (`ServerHost::fake_player`,
`PlayerRef::remove_fake`) and attempts to place each fake beside the issuing player.

## Build identity

The manifest pins Minecraft 26.3, Sunrise build
`e8f7d1528fd3384287110e52b62f770e0bae0df6`, and horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. These values match the
Starling 0.9.3 source snapshot's documented upstream build identity and its
example native package pins.

## Important status

**Source draft only — not yet compiled or packaged.** The API references were
checked against the available Starling 0.9.3 source snapshot at
`ds666643431/starling-0.9.3-zh-cn@c0631ca9eb0efa068377fc75fe61a7fcc7578b15`.
That source snapshot identifies the same upstream game build, but is not itself
a successful build test of this mod.

The original datapack's combat/AI routines are not ported yet. The next step is
to compile this crate with the matching Sunrise SDK and fix any compiler/API
errors before producing an installable native `.smod` package.
