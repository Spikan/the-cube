THE CUBE — LDtk Visual Level Pipeline
=====================================
1. Download the free LDtk editor: https://ldtk.io
2. Open `levels/act1.ldtk` in LDtk to view and edit all 10 rooms of Act I visually!
   - Layer `Tiles` (IntGrid 16x16):
       1 = Solid stone
       2 = One-way platform
       3 = Floor spikes
       4 = Prism `/` (45° crystal mirror)
       5 = Prism `\` (45° crystal mirror)
       6 = Ice Kicker right (`>`)
       7 = Ice Kicker left (`<`)
       8 = Slope up-right (`/`)
       9 = Slope up-left (`\`)
   - Layer `Entities`:
       Enemy (field `kind`: AshHusk, CenserWisp, ShieldAcolyte, KilnBrute, KilnWarden)
       Bell, Urn, Lever (field `flag_id`), Barrier (field `id`),
       Shrine, Ashton, Merchant, Torch, Pedestal, Tablet, Door,
       Coin (floating sightline coin), PitRespawn (moat recovery anchor)
   - Room Rules (enforced by `cargo test -p cube-engine`):
       All 10 rooms must have 0 overlaps and strictly orthogonal `DoorLink`s
       with an exact 32px (2-tile) gap.
3. Hit Save in LDtk and press **F5** while the game is running to hot-reload your edits
   immediately—zero recompiling required!
