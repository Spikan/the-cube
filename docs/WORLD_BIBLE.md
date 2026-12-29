# THE CUBE — World & Lore Bible

> **Tone North Star:** *Blasphemous* / *Hollow Knight* / *Castlevania: Symphony of the Night* dead-serious gothic worldbuilding colliding head-on with an oblivious, lovable, sunglasses-wearing block of ice who speaks strictly in the third person and is 100% convinced the entire burning megastructure is a high-budget revival of *Prank'd*.

---

## 1. The Creation Myth: The Abbey of the Three Kilns

Centuries ago, three primordial subterranean furnaces — **The First Kiln (Ember)**, **The Second Kiln (Clockwork)**, and **The Third Kiln (Sovereign Ash)** — began to stir beneath the mountain range, threatening to reduce the entire realm to cinder.

To keep them asleep, the vanished founder **Archbishop BDB** raised the **Abbey of the Three Kilns** directly over the vents and assembled an extraordinary order:
- **Master Bobakanoosh** engineered the abbey's towering **Cooling Flues**, piping glacier meltwater down from the summit to chill the furnace walls.
- **Tarnished Bells** were hung throughout the naves to dampen seismic tremors before the Kilns could wake.
- **45° Crystal Prisms** were mounted in the skylights to channel cold starlight into the deepest shafts.
- **The Just King** swore a sacred oath to guard the **Third Kiln** in the name of the heavens.

For an age, the Kilns slumbered. Then everything unraveled:
1. **Archbishop BDB** vanished without a word — leaving behind solemn steles, unfinished decrees, and an unbroken mystery. *(Truth: he got sick of the itchy ceremonial hat, took off the robes, and retired to lounge on impossible ledges as **Purple Justin**.)*
2. **The Cursed Prophet** foresaw that the Kilns would reignite and the heavens would stay silent — and was sealed away in the Sunken Archives for heresy.
3. **The Just King** watched his realm burn to ash while the gods never answered, shattering his faith and turning him into a hollow monarch who openly declares the falsity of all deities.
4. **Ashton** — an ash man and washed-up former host of *Prank'd* — retreated to the freezing abbey ruins simply to be left alone. When the Kilns began waking, he tried to bar the causeway…
5. …only for **The Cube** to slide straight off the summit in jet-black sunglasses, hyped for what he believes is Ashton's biggest prank special yet.

---

## 2. The Cast

| Character | Role | Zone(s) | Personality & Hook |
| :--- | :--- | :--- | :--- |
| **The Cube** | Protagonist | All | Glossy block of ice in jet-black sunglasses. Speaks **strictly in the third person** (`"The Cube"`, never `"I"`), says `"um"` and `"yeah"` a lot, genuine trans ally, blissful *Prank'd* superfan. |
| **Ashton** | Reluctant Guide / Foil | All (Thresholds) | Ash man, former *Prank'd* host. Exhausted, knows how lethal the Kilns are, insists there are no cameras, genuinely baffled by why he keeps talking to an ice cube. |
| **Quinn** (`they/them`) | Black-Mage Merchant | `R01` Cameo → Zone 2 Hub | Hooded, gender-ambiguous shadow-mage with twin glowing golden eyes and orbiting obsidian wisps. Collects Abbey Gold (**"Yellow Circles"**) and runs **Quinn's Lantern Bazaar** in Clockwork Keep. |
| **Uncle Semtex** | **Gadget #1** (All-Rounder) | Early Zone 2 | Sentient blinking sticky-grenade who calls The Cube *"nephew"*. Sticks to enemies/walls/bells, banks off 45° Prisms (with 360° slow-mo Aim-Throw), cracks bronze walls, detonates, then recharges & returns. |
| **Master Bobakanoosh** | Fast-Travel Engineer | Zone 2+ | Introduces himself casually as *"Bobakanoosh"*—a janky, soot-covered wrench-whacker who hacks the old cooling flues into pressurized **Frost Flume** ice-waterslides. Later steles & NPCs reveal he is universally revered as **"Master Bobakanoosh, Grand Architect"**. |
| **Tom-E the Magical Tome** | **Gadget #2** (Arcane Utility) | Zone 3 | Sentient floating enchanted grimoire offering nerdy arcane/utility contrast to Uncle Semtex in the swappable Gadget slot (homing frost-bolts, rune-platforms, hidden wall sight). |
| **Purple Justin** *(Archbishop BDB)* | Recurring Secret NPC | Hidden in Every Zone | Chill purple guy perched in increasingly absurd, hard-to-reach nooks handing out rewards (*Mister Mushroom* energy). Solemn steles revere **"Archbishop BDB"** (kept strictly ambiguous; The Cube innocently guesses wholesome acronyms like `"Um, Big Donut Baker? Yeah?"`). Late-game reveal: **Purple Justin *is* Archbishop BDB** off-duty. |
| **The Just King** | Major NPC → **Surprise Boss** | Zone 4 (Third Kiln) | Broken, disillusioned monarch who solemnly declares the falsity of deities across 3 haunting encounters—creating sharp *Dark Souls*-meets-*Prank'd* contrast—before snapping into a climactic surprise boss fight. |

---

## 3. Boss Roster

1. **The Belfry Keeper** *(Zone 1: The Ashen Belfry — `R07`)*
   - Horned bronze sentinel guarding the bridge seal. Halberd dash-cleaves, leaping overhead slams, and bullet-hell blooms staggered by ringing Tarnished Bells.
   - **Reward:** **Frost Spikes** (permanent North-button traversal & combat power).
2. **The Grickus** *(Zone 2: Clockwork Keep)*
   - Dreaded calamity monster sealed deep beneath the roaring gear-works; whispered about on ancient steles as an unstoppable terror, while The Cube assumes it's a gnarly stunt mascot.
3. **The Cursed Prophet** *(Zone 3: Glacial Aqueducts & Sunken Archives)*
   - Doomed blind oracle of the awakening Kilns, fighting with sweeping cursed-scripture patterns and bell-silencing wards.
4. **The Just King** *(Zone 4: The Third Kiln & Ashen Throne)*
   - Surprise climactic boss fight — a tragic, regal duel against the shattered monarch who has renounced every god in the heavens.

---

## 4. Macro-World Architecture (One Continuous `levels/world.ldtk`)

Designed as a **55–65 room interconnected Metroidvania web** where every zone links to at least 2 others via distinct powers, gadgets, and shortcuts:

```mermaid
flowchart TD
    Z1["Zone 1: The Ashen Belfry (15 rooms · LIVE DEMO)\nPlum twilight stone · Bells · Frost Spikes · Belfry Keeper"]
    Z2["Zone 2: Clockwork Keep (~16 rooms · East)\nBrass gears · Quinn's Bazaar · Uncle Semtex · Bobakanoosh · The Grickus"]
    Z3["Zone 3: Glacial Aqueducts & Sunken Archives (~14 rooms · Below)\nFlooded ice-pipes · Prism shafts · Tom-E · The Cursed Prophet"]
    Z4["Zone 4: The Third Kiln & Ashen Throne (~15 rooms · Deepest + Crown)\nBasalt cathedrals · The Just King (NPC -> Surprise Boss) · Final Kiln"]

    Z1 -->|"Spire Keystone (R09) / Kiln Bridge (R13)"| Z2
    Z2 -->|"Cracked Bronze Floor (Uncle Semtex)"| Z3
    Z3 -->|"Frost-Spikes Chimney"| Z1
    Z2 -->|"Deep Gear Elevator"| Z4
    Z3 -->|"Flooded Sluice Gate"| Z4
    Z1 -.->|"Frost Flume Fast Travel (Master Bobakanoosh)"| Z2
    Z2 -.->|"Frost Flume Fast Travel"| Z3
    Z3 -.->|"Frost Flume Fast Travel"| Z4
```

### Progression & Control Philosophy
- **3 Core Movement Verbs (always on, never swapped):**
  - **Jump** (`A` / `Cross` / `Z` / `Space`)
  - **Dash / 360° Bullet-Time Aim-Launch** (`X` / `Square` / `L-Click`)
  - **Frost Spikes** (`Y` / `Triangle` / `C`) — permanent traversal/shatter power
- **1 Dedicated Swappable Gadget Slot** (`RB` / `R1` / `Right-Click` / `E`, with 360° slow-mo Aim-Throw synergy):
  - **Uncle Semtex** (Zone 2 intro all-rounder) ↔ **Tom-E the Magical Tome** (Zone 3 arcane utility)
- **Fast Travel (Frost Flumes):**
  - Unlocked by meeting **Bobakanoosh** early in Zone 2. Discovering & whacking open a zone's **Frost Flume Valve** connects it to the high-speed underground ice-chute network — launching The Cube between zones with a kinetic tube-ride beat and fresh Bobakanoosh banter.
- **Lean, Curated Relics (Zero `+1` Stat Filler):**
  - Act I has strictly **4 intentional pickups**: `Refraction Lens` (`R10`), `Resonant Clapper` (`R11`), `Rime Heart` (`R08` behind Frost Spikes barrier), and `Spire Keystone` (`R09`).
  - Zone 2 escalates movement & combat with **Quicksilver Glaze** (`2×` Air-Launch) and **Mirror Shades** (Slide-Parry projectiles), plus **Quinn's Lantern Bazaar** giving Abbey Gold (**"Yellow Circles"**) real payoff.
