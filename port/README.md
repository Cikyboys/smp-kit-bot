# SMP Kit Bot — Starling 0.9.3 native port

This branch contains the first native fake-player lifecycle port.

## Commands implemented in source

- `/pvpbot spawn`
- `/pvpbot spawn <count>` (1–8 per invocation; 32 tracked maximum)
- `/pvpbot list`
- `/pvpbot remove`
- `/pvpbot remove all`

The implementation uses Sunrise's fake-player API (`ServerHost::fake_player`,
`PlayerRef::remove_fake`) and moves each created fake next to the issuing player.

## Important status

**Source draft only — not yet compiled or packaged.** The Starling 0.9.3 API
signatures were checked against the available source snapshot at
`ds666643431/starling-0.9.3-zh-cn@c0631ca9eb0efa068377fc75fe61a7fcc7578b15`.
That snapshot is not proven to be the exact SDK behind the user's installed
build hash `e8f7d1528fd3384287110e52b62f770e0bae0df6`.

The native package manifest must pin the exact Sunrise and mixins revisions
for the installed build before `cargo sunrise-mod build` can produce a
loadable native package. Do not install this source folder as a datapack.
The original datapack's combat/AI routines are not ported yet.
