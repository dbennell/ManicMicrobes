# The zoo, and what it is waiting for

Why the slide holds one strategy instead of a dozen, what would have to be true for the rest of
them to live, and the order to do it in.

Read `docs/ECONOMY.md` first, and `docs/FEEDING.md` §4. This document does not re-derive them; it
puts their conclusions next to each other and argues that they add up to something neither of them
says on its own.

---

## 0. Where this stands, for whoever comes back to it

> **Economy 2 ships now** (`docs/ECONOMY.md` §20). Everything below measures economy 1. What this
> document asked for — a world that can tell one way of making a living from another — is now
> asked every night by `tests/goals.rs`, against the economy that ships, rather than argued here.

### What is settled

- **The economy is differentiated already.** Four pathways, each naming its own substrate, oxidant
  and waste, and per-chemical energy yields that actually pay: lipid at 1536 against sugar's 1024,
  read through `Metabolism::latent_of` and asserted by `metabolism`'s own tests. M10.3 did this
  deliberately and it works. A cell that burns the richer substrate really does earn more.
- **The world is not differentiated at all.** `light_occlusion` is zero in
  `MetabolicRates::default`, so light is a non-rival good: a chloroplast reads the value at its
  centre square and does not decrement it. Nothing shades anything but a barrier.
- **That zero is real and it is not the binding constraint.** §2 has the mechanism and it holds: a
  world whose energy input scales with population has no energy ceiling. §5 then measured what
  switching it on actually does, and the answer is the opposite of what this document first claimed
  — see §5.1. The first draft of §1 and §2 argued light rivalry was the keystone. It is not, and the
  experiment that was put first precisely to test that is what found out.
- **Heterotrophy is a cost centre, not an income, and that is the binding constraint.** Every
  archetype in the library carries a chloroplast; `gross` income is a flat 2,400 across all fourteen
  shipped genomes and only the `upkeep` column distinguishes them. So any change that thins the
  light kills the highest-upkeep loadout first, and that is always the heterotroph. §5.2.
- **The vent is the existence proof.** `the_vent` and `the_black_smoker` run at autotroph zero and
  scavenger 716 and 672 permille *today*, with no changes. They work because light is genuinely not
  on offer, so the chloroplast everybody carries earns nothing and the lysosome is the only income
  in the world. That is what §4's third condition looks like when it is met.
- **`rulesets/rival_light.ron` exists, is measured, and is used once** — occlusion at 128 and
  `rigidity_gain` at 16384, one ruleset rather than two settings because *neither does anything on
  its own*. Its header says making light rival is "the only dial measured so far that changes which
  strategy wins", which §5 confirms in an unexpected direction: it changes it *towards the
  autotroph*. Only `the_thicket.ron` inherits it.

### What this document is for

The zoo is not a list of features to build. Almost every mechanism it needs is already in the tree,
built and measured and switched off — each for a good local reason, and never switched on together.
So this is a document about **composition and defaults**, not about invention. §6 lists the four
things that are genuinely absent, and it is a short list.

### How to run any of it

```
cargo test --release -p mm-core --test regime_matrix -- --nocapture   # the library, both ways
cargo run -p mm-cli -- run scenarios/soup.ron --ruleset rival_light   # any world, rival light
cargo test --release -p mm-core --test transport_probe -- --ignored --nocapture
cargo test --release -p mm-core --test motility_probe -- --ignored --nocapture
```

---

## 1. The finding, in one line

**Every mechanism that would make the world discriminate between strategies is defaulted to zero,
and the one dial known to change which strategy wins is enabled in one scenario out of eighteen.**

The pattern is consistent and each instance is individually defensible:

| dial | default | what it would do | why it is off |
| --- | ---: | --- | --- |
| `light_occlusion` | 0 | makes light rival — a cell is shaded by what lies over it | "zero switches it off, which is how every test written before it runs" |
| `rigidity_gain` | 0 | closes occlusion's escape route, which is *size* | same, and it does nothing without occlusion |
| `leak_fraction` | 0 | a wounded cell leaks, so a wound feeds the wounder | `FEEDING.md` §8 ranks it first of everything and it has not been done |
| `crowding_damage` | 0 | being buried costs something | on the evidence at the time |

Read one at a time, each of those is a careful decision. Read together, they are a world that
cannot tell one way of making a living from another, and the reason is §2.

---

## 2. Why "no energy ceiling" is the root of all of it

`MetabolicRates::light_occlusion`'s own doc comment states the mechanism and does not overstate it:

> the plane is prescribed from a closed form every fluid step, a chloroplast reads the value at its
> centre square and does not decrement it, so nothing shades anything but a barrier and absorption
> is not competed for. **Energy input therefore scales with *population* rather than with area, and
> a slide has no energy ceiling at all.**

Every absence in the zoo follows from that one sentence, and they follow in a chain rather than
separately:

1. **No ceiling, so autotrophs are never limited.** They fill the slide. Population is bounded by
   something else — matter, space, turgor — but never by the energy coming in.
2. **So there is never surplus biomass concentrated anywhere.** A heterotroph eats what an
   autotroph could not use, and in a world with no energy ceiling there is no such thing. The niche
   is not underpriced; it does not exist.
3. **So being buried is free**, and there is no vertical structure. No mats, no biofilm, no rind
   and core. `SPEC` §17.8 measured exactly this — a dense pack has no interior — and named light as
   the reason.
4. **So nowhere is better than anywhere**, and motility never pays. `ECONOMY.md` §4b concluded
   precisely that: *"motility is nearly free, and nearly useless, because on a uniformly lit slide
   there is nowhere better to be."* Which is also why §14's discovery that **nothing can swim
   anyway** (thrust under 192 `Q10` is net negative against its own wake) has never cost anything
   visible. Two independent faults, hiding each other.
5. **And because light is free, a chloroplast is strictly dominant.** Every genome in `genomes/`
   carries one. Every "strategy" in the library is therefore respiration with extra upkeep bolted
   onto it, which is why the fitness gradient over loadouts points at *shed organelles* —
   `ECONOMY.md` §1's anti-complexity ratchet.

§1 reads that ratchet as a pricing problem and says so: *"no reprice of `OrganelleCatalogue`
can fix it, because no entry in the catalogue except the mitochondrion appears in the income
expression at all."* That is true and it is the smaller half. The larger half is that **the income
expression has no ceiling term**, and a strategy cannot be paid for being efficient in a world
where the resource it is efficient with is free.

---

## 3. The evidence already in the tree

Two independent scarcities exist in the library, and both of them produce a mixed community. The
other fifteen scenarios have neither and are monocultures. Measured at 10,000 ticks with the four
shipped strategies seeded into each, guild shares in permille of the population:

| scenario | scarcity | producers | osmotrophs |
| --- | --- | ---: | ---: |
| `the_thicket` | rival light | 753 | **240** |
| `the_lean_water` | lean nutrient | 227 | **773** |
| `soup` | none | 955 | 45 |
| `the_short_night` | none | 999 | 1 |
| *(twelve more with none)* | | ≥955 | ≤45 |

The thicket-against-soup comparison is not controlled — they are different worlds — so the
load-bearing statement is `the_thicket.ron`'s own, made by whoever built it: *"It does not work
without occlusion — at `light_occlusion: 0` the same sweep only moves `buried`."* §5 is the
controlled version, run both ways on the same worlds.

A third observation belongs here because it is the same shape. `m8_ecology`'s degenerate-optimum
acceptance test read guild columns rather than lineage shares, and the founder kit hands every
seeded cell a finished chloroplast — so the producers column sits at 955–999 permille across
fifteen of the eighteen scenarios and the test could only ever fail while measuring nothing but the
kit. **The library was reporting a monoculture that was partly an artefact and partly real, and no
instrument distinguished the two.** `mm_core::census` is that instrument now.

---

## 4. What a way of making a living needs

Three things, and a strategy is missing exactly as many of them as it is unviable:

1. **Its own income term.** Something it does that adds to `cells.energy` by a route the others do
   not have. *Present.* Pathways with distinct substrates and distinct yields.
2. **Its own binding constraint.** Something that limits it which does not limit the others
   equally. *Mostly absent.* The mitochondrion currently caps everyone identically — `gross` income
   is a flat 2,400 across all fourteen shipped genomes — so every strategy is competing on the same
   axis and the cheapest loadout wins.
3. **A place where its constraint binds loosest.** *Absent by default, available by ruleset.* This
   is what §5's matrix is for.

The three are ordered by how hard they are to add and inversely by how much they buy. The first is
done. The third is a default and a set of scenarios. The second is the real work, and §6 is what it
consists of.

---

## 5. The regime matrix

> **Superseded by §10.15, and it is the window rather than the method.** Every number in this
> section is a **10,000-tick** reading, and a predator's curve in this engine is flat and then
> explosive — a dozen cells until t≈40,000 and a slide eaten to extinction by t=160,000 (§10.4).
> Re-run at 60,000 ticks the same harness gives **auto 3, hunt 9, filt 10** of twenty-two worlds
> against this section's autotroph sweep. So the conclusions below — and §5.1's, §5.2's and
> §5.3's, and the order of work in §7 that follows from them — are about a transient. The method
> is sound and the table is left exactly as it was; what it needed was longer.

The controlled version of §3: the whole library, twice, with the same four archetypes seeded into
each world by `World::place_community`, censused by lineage rather than by loadout.

The claim under test is deliberately **not** "the heterotroph is viable". It is that the *ranking*
differs — between the two arms, and between scenarios within the rival arm. A world where one
archetype tops every column is a world with one answer, however many organelles it offers.

Eighteen scenarios, four archetypes at eight founders each, 10,000 ticks, mutation on. Shares are
permille of the living population, by descent.

```text
                                --- default rules ---          --- rival light ---
scenario                     auto  scav  hunt  filt     auto  scav  hunt  filt
soup                         501‰   54‰  110‰  333‰     701‰    0‰    3‰  295‰
photosynthesis_or_die        373‰  160‰  466‰    0‰     541‰  209‰  248‰    0‰
predator_introduction        402‰   94‰  185‰  317‰     742‰   14‰    0‰  241‰
the_long_dusk                411‰  163‰   78‰  346‰     549‰   86‰    0‰  363‰
archipelago                  393‰  151‰  181‰  274‰     413‰  197‰  192‰  196‰
archipelago_control          427‰  130‰  157‰  285‰     625‰   85‰    0‰  288‰
seasons                      396‰   14‰  545‰   43‰       1‰    0‰  998‰    0‰
the_vent                       0‰  716‰  283‰    0‰       0‰ 1000‰    0‰    0‰
the_drift                    277‰  195‰  493‰   33‰     308‰  402‰    3‰  284‰
the_black_smoker               0‰  672‰  327‰    0‰       0‰  998‰    1‰    0‰
the_thicket                  395‰  125‰  147‰  331‰     587‰   55‰    0‰  357‰
the_marbles                  501‰   54‰  110‰  333‰     701‰    0‰    3‰  295‰
the_lean_water               309‰  113‰   19‰  557‰     258‰   62‰   17‰  661‰
the_short_night              339‰  328‰    0‰  332‰     492‰  467‰    0‰   40‰
the_shallows                 515‰  472‰    4‰    7‰     982‰   17‰    0‰    0‰
the_tide                     432‰  163‰  134‰  269‰     703‰    2‰  294‰    0‰
the_scattering              1000‰    0‰    0‰    0‰    1000‰    0‰    0‰    0‰
the_slow_gyre               1000‰    0‰    0‰    0‰    1000‰    0‰    0‰    0‰

scenarios won, default rules: auto 12 scav 2 hunt 3 filt 1
scenarios won, rival light:   auto 13 scav 3 hunt 1 filt 1
```

### 5.1 Rival light does not open a heterotroph niche. It closes one.

**The hypothesis this document was built on is false**, and the experiment §7 put first is what
falsified it. Making light rival does not cap the autotroph and hand the surplus to anybody. It
moves the autotroph *up* — 501 to 701 on the soup, 402 to 742 on the predator slide, 515 to 982 on
the shallows — and it takes the hunter out almost everywhere: three scenarios won becomes one, and
the hunter's share goes to **zero** on six worlds where it previously held between 78 and 185
permille.

Even `the_thicket`, the one scenario written for these settings, gets *less* diverse under them:
auto 395 → 587, scav 125 → 55, hunt 147 → 0.

### 5.2 Why, and it is the same fact §6.1 is about

**All four archetypes are autotrophs with side-jobs.** Every one of them carries a chloroplast, and
`ECONOMY.md` §1's table is the proof: `gross` income is a flat 2,400 for all fourteen shipped
genomes, and what distinguishes them is only the `upkeep` column — the scavenger's lysosome at 568,
the sentinel's spike and stomach and touch sensor at 897, against the ancestor's 460.

So cutting light income does not redistribute anything. It thins every cell's margin by the same
proportion, and **the loadout with the highest upkeep dies first.** The heterotrophs have the
highest upkeep, because their feeding organelles are pure cost sitting on top of the same
photosynthetic income as everybody else.

Light rivalry cannot help a heterotroph while heterotrophy is a cost centre rather than an income.
That is not an argument against making light rival — §2's mechanism is real, and a world whose
energy input scales with population still has no ceiling. It is an argument about **order**, and it
reverses §7's.

### 5.3 What the matrix found that was not being looked for

The default column is better than the guild-census reading in §3 suggested, and the difference is
the instrument. Guild columns said fifteen of eighteen were monocultures. Lineage shares say the
autotroph wins twelve and **six worlds already have a different winner**:

- **`the_vent` and `the_black_smoker`: the autotroph is at zero and the scavenger holds 716 and 672
  permille.** These are functioning heterotroph worlds, today, with no changes at all. What makes
  them work is the thing §4 asks for and nothing else in the library has — light is genuinely not on
  offer, so the chloroplast everybody carries earns nothing and the lysosome is the only income in
  the world. **The vent is the existence proof.**
- `photosynthesis_or_die` (hunt 466), `seasons` (hunt 545) and `the_drift` (hunt 493) are hunter
  worlds under default rules.
- `the_lean_water` is a filter-feeder world (filt 557, and 661 under rival light — the one archetype
  rival light *helps*, because a holdfast needs moving water rather than contact with other cells).

And `seasons` under rival light is the strangest row in the table: auto 396 → 1, hunt 545 → 998. A
near-total hunter monoculture. Unexplained, and worth its own investigation.

`soup` and `the_marbles` return byte-identical numbers in both arms, which confirms separately that
the marble scenario's physics overrides do not touch the ecology at 10,000 ticks.

---

## 6. What is genuinely missing, not merely switched off

Four things. Two of them were found by trying to write a predator and failing.

### 6.1 Heterotroph throughput is out of reach in one organelle

A lysosome's digestion capacity is `param × throttle` (`ecology.rs`, the scan), and `param` is a
`u8`. So one lysosome delivers at most 255 `Q10` a tick of carrion-turned-substrate, against a
mitochondrion at param 50 that wants 3,200 and a chloroplast at param 60 that supplies 3,840.

Measured directly: on a pitch-dark slide thick with carrion, `scavenger.mm` grew from four cells to
twelve and then died, and thinning the larder from 400 per square to 50 barely moved the result
(twelve against nine). **Supply is not the constraint; conversion is.** The ancestor control, which
has no lysosome, died immediately — so carrion was genuinely what fed the others. The route works.
The rate cannot be lived on.

This is the same shape as `ECONOMY.md` §11.2's hoarder: *"The strategy was not mispriced; it was
out of reach in one organelle, and no amount of tuning a single number could have found it."*

### 6.2 Engulfment leaves no carrion, so an engulfer gets bricks and no bread

Engulfment was built to satisfy both of `FEEDING.md` §4's conditions at once — the body arrives
inside the predator, and it arrives as *structure*, which steps around the mitochondrion's
conversion cap. It does both. What it also does is set `cells.mass[j] = 0`: the victim is absorbed
whole and **leaves no carrion behind**.

So an engulfer cannot digest its own kill. It receives structural carbon, which is building
material, and no substrate, which is the only thing a mitochondrion burns. Engulfment and
scavenging do not compose, and the mechanism that solved ownership removed the energy route in the
same stroke. `genomes/engulfer.mm` is the demonstration: it builds exactly the body it is written
for — mass 147, six organelles, by tick 100 — sheds its own chloroplast to pay for the rest by tick
300, and is dead by 700. Starved, not poisoned; peroxide never exceeds 11 and damage stays at zero.

**The fix is internal digestion, and it is one mechanism for four problems.** Engulf, and the body
enters the vacuole as a *held carrion store*; the lysosome digests that store internally over many
ticks into substrate. That is a phagosome, it is what a real phagocyte does, and it fixes:

- ownership — the meal is inside, where nothing else can reach it;
- the substrate route — internal carrion becomes burnable, so an engulfer can eat;
- composition — engulfment and the lysosome finally work together instead of excluding each other;
- the peak-rate cap of §6.1 — digestion is spread over time from a store, so the throughput a
  lysosome needs at any instant is small.

It also gives the vacuole a second reason to be large, which is the first time size has bought
anything but a bill.

### 6.2a It was built, it works, and the engulfer still dies

Both halves landed. A lysosome now draws from the interior before the square, and engulfment hands
over the victim's cytoplasm as itself, its minerals as themselves, and its body as carrion inside
the eater. `engulf.rs::a_swallowed_cell_hands_over_its_cytoplasm` holds the mechanism to it.

**It did not save `engulfer.mm`.** Seeded into `predator_introduction.ron` against 24 ancestors,
20,000 ticks, with and without a rival scavenger:

```text
  with a scavenger      engulfer  0 0 0 0 0 0 0 0    extinct by tick 2,500
  without one           engulfer  0 0 0 0 0 0 0 0    extinct by tick 2,500
  sentinel, same slide  sentinel  187 203 226 197 182 130 93 68    held
```

Which is what the solo measurement already implied and nobody read carefully enough: it dies at
about tick 700 **of its own upkeep, before it has eaten anything at all.** A food route is no use
to a cell that cannot afford to stay alive long enough to use it.

So §6.1 and §6.2 are discharged and the wall behind them is exactly where §6.4 said it was. The
order of work in §7 stands, with step 2's prediction now answered in the negative: cells that *can*
eat still cannot live, because six organelles is unaffordable. The next lever is not another
feeding mechanism. It is §6.4 — either the specialisation ceiling, or multicellularity as the
cheaper way round it.

### 6.2b And now it lives, because a meal became a body

§6.2a ended "the feeding fix works and the engulfer still dies". It does not any more, and the
missing piece was not economics.

A swallowed body only ever became *fuel*: the lysosome converts carrion to the pathway's
substrate and nothing routed it to structure. Measured on one median prey — mass 60, charge 400 —
the meal delivered **substrate +53, mass +0**, and the victim's 400 units of charge were
dissipated against the 37 the flesh was worth. So a predator was fuel-rich and brick-poor, and a
late-introduced engulfer died at energy 490 with its mass stuck at 98: under its own divide weight
of 140, under the two-to-one bulk gate, and not starving in the least.

Two `EcologyConfig` dials, both shipped on and neither an ISA bump (`docs/ECONOMY.md` §18):
`digestion_structural_share` splits digestion between brick and fuel, and
`engulf_charge_recovery` keeps an eighth of the victim's charge instead of burning it —
`JXFER` has moved charge between cells since M7, so a parasite could already drink what a predator
had to waste.

And one genome change, which is the half the engine cannot supply. Growth is capped at
`q10(membrane.param)`, so the ancestor's wall of 24 leaves a predator whose organelles weigh over
a hundred with no room at all. `engulfer.mm` now builds its wall at 200. Dropped into 3,297
settled ancestors — the case it has always failed, because introduction is harder than co-seeding:

| `engulfer.mm` | outcome |
| --- | --- |
| wall 24 | 15 cells, then extinct by t=12,000 |
| wall 200 | 15, 8, 7, 7, 9, **11 at t=28,000**, 215 meals, mass p90 206, still climbing |

Nothing else changed. It compounds through the bulk gate: a predator that can grow qualifies for
larger prey, and one that cannot is stuck eating whatever is under half its own build weight,
which in a settled slide is nothing at all.

**`stalker.mm` is untouched by this and still dies** — 11,220 wounds and 0 meals on the same
slide. It stabs and gains nothing, because a wound leaks only when `bleed_rate` is non-zero, that
is still 0, and turning it on was measured not to save it either: what leaks is matter, and §5.2's
point stands that matter is not income. Charge recovery makes that gap wider rather than narrower.
So §7's first item is now half-answered — **swallowing is a living; stabbing still is not.**

### 6.3 Nothing swims — **withdrawn, and fixed in `ECONOMY.md` §14.7**

*This section is left standing because its second half is still true and its first half is the
reason M3's motility results were never trusted. But the headline is stale.* `ECONOMY.md` §14.7
repaired it in two changes to `sensing::step_physics`: a cilium's reaction no longer accumulates,
and a cell is not carried by its own wake. Measured after, displacement is exactly linear in
thrust with **zero loss at every power**, and `drifter.mm` goes from −8.5 squares in 600 ticks to
+121.5. What survives below is the *consequence* — every motility figure in this project predates
a body that could move forward, so none of them has been re-taken.


`ECONOMY.md` §14.1: a cell below 192 `Q10` of thrust is driven *backwards* by its own wake. One
cilium at param 20 produces thrust 80 and a net displacement of **−4.5** against +4.6 with the
fluid solver off. Every cilium in the library is under the threshold.

This blocks every strategy whose constraint is *encounter*: the hunter, the chemotroph following a
plume, anything migrating between light zones. It is currently invisible because of §2.4 — there is
nowhere better to be, so nothing has wanted to move. Fixing it before fixing §2 would be fixing a
capability nothing has a use for.

`stalker.mm` is the cautionary case and it is worth reading. It is the only genome with its senses
wired to its thrusters, and it is the *worst* of the four armed genomes: seeded into the food web it
is extinct by tick 5,000 where blind `predator.mm` at least reaches 79 cells. Its own header says
why — the signature is "a homing sense and not a searching one" with an `em_range` of six squares,
and `Spread` puts founders some fifty squares apart, so it reads a gradient of exactly zero and sits
perfectly still while the blind genomes wander into something. **Eyes with no search behind them are
a liability.** What that wants is a run-and-tumble: wander while the gradient is zero, steer when it
is not. Nothing in `genomes/` does that.

### 6.4 Nothing specialises, and multicellularity is the cheaper way round

`ECONOMY.md` §12.1, measured with matched pairs built by hand so mutation never had to find them:

```text
 pairs  organelles   population   starved   poisoned
     1           4          818     2,177          0
     2           6          666       737          0
     3           8            0        16        153
     4          10            0         0         32
```

Eight organelles is fatal. Every interesting body needs more than six: an engulfer needs the vacuole
*and* the mass, a hunter needs the spike and the stomach and the senses, a filter feeder needs the
holdfast and somewhere to put what it catches.

**Multicellularity is the cheaper route around this than raising the ceiling**, and it is already
built. Junctions exist, `JXFER` moves matter and energy between joined cells, and two cells split
the organelle budget between them — so a spiker joined to a digester is two four-organelle bodies
doing what one eight-organelle body cannot. It also solves §6.2 socially rather than mechanically:
the wound is made by one cell and digested by its partner before the carrion can diffuse to anyone
else. That is a real answer to `FEEDING.md` §4 that does not need §12.1 fixed at all.

---

### 6.5 Nothing slept, and now something does — in one world, and not by seeing the night

Added after §6.4 because it is smaller than the four above, and because what it half-does is
worth recording precisely: the pricing works and pays, the *sense* that would make it a response
to nightfall does not exist.

**The mechanism landed.** `OrganelleSpec::upkeep_throttled` (ISA 14, `docs/ECONOMY.md` §17) makes
three quarters of a mitochondrion's, chloroplast's, chemosynthetic granule's, lysosome's and
diazosome's upkeep follow `control[0]`, so a cell that shuts an engine stops paying the working
rate for it. Measured at +39% on lifespan in the dark. Before it, `OSET`ting a throttle to zero
lowered what an organelle *produced* and not a unit of what it cost, which is why no shipped genome
had ever closed one.

**The sense did not, and now it does (ISA 15).** A photosensor reported ambient light as `light / Q10_ONE`, and
`the_short_night.ron` — the one shipped day/night world — runs between 128 and 1024. The whole
cycle therefore reads as the integer **0** — measured, twenty distinct raw values between 128 and
1023 and one distinct reading, in `tests/light_resolution.rs`. Not "zero except at noon": the
triangle peaks at 1023, one short of the divisor, so the reading never reaches 1 at all. *A genome
on that slide has no bits of information about the light.* This is the same defect `sensing.rs`'s
own pH-sensor note describes and fixes for itself, and it has a direct bearing on the matrix in §5: `the_short_night` is listed
there with "scarcity: none" and a 999‰ producer monoculture, and part of the reason is that the
one strategy its name proposes is not expressible. A world cannot select for something no genome
can perceive.

**And the first genome to use it wins in exactly one world, which is the interesting part.**
`genomes/sleeper.mm` is `ancestor.mm` plus one gene: it shuts the chloroplast when the cell holds
less than four units of carbon dioxide. Five seeds each, 20,000 ticks:

| world | ancestor | sleeper | result |
| --- | ---: | ---: | --- |
| `the_lean_water` | ~2,190 | ~2,570 | **wins 5 of 5**, +14% to +20% |
| `the_thicket` | ~1,155 | ~1,053 | loses 5 of 5, −5% to −10% |

It idles on a third of its cell-ticks in both. The split is not about how often it sleeps, it is
about whether sleeping buys anything: **`the_lean_water` is the one world in the library whose
limit is not area** (§16), so a unit of upkeep saved turns into another cell. `the_thicket` is
area-bound, the saving has nowhere to go, and the gene's instructions are a dead loss.

That is the first "same physics, different answer in a different world" this document has been
able to show for a mechanism rather than for a starting population, and it is what §7.4 wants an
acceptance test to assert.

That defect is fixed. ISA 15 put the three ambient readings on `SENSE_GAIN` — the same 256 the
*gradient* readings have used since M3, whose note says that handing genomes a zero to navigate by
"is what starved M3's chemotaxis acceptance test". This was that bug's second site. The same cycle
now reads `54 76 98 … 255 … 54 32`, and no shipped genome moved, because `stalker.mm` is the only
one carrying a photosensor and it reads the glow gradients, which never went through the amount
divisor.

### 6.5a Two wrong diagnoses, kept because of how they were wrong

The genome lost everywhere for its first three measurements, and both explanations offered for
that were false. They are recorded because neither was visible by reading the code and both are
the kind of mistake that is easy to repeat.

**"It is chattering."** The story was that an instantaneous gate on an intermittent resource shuts
an engine needed again a tick later. Measured: the cell holds three to forty whole units of CO2,
never once drops below one, and the chloroplast was **never shut at all**. A gate that looks like
it is failing to pay may simply not be running.

**"It is instruction overhead."** Raising `instr_per_tick` did not close the gap monotonically —
8 and 16 gave the same deficit and 32 reversed it — which no per-tick tax explains.

**What it actually was: gene order.** The driver ran `EXPRESS #feed` before `EXPRESS #sun`, and
`#feed` eats forty units of carbon dioxide, so the gate read a freshly topped-up cell every time.
It fired on **0%** of cell-ticks while a third of the population sat below its threshold at *end*
of tick — and those cells were low because they had photosynthesised, which happens after the gate
has looked. The gene was testing a condition its own genome prevented. Swapping two `EXPRESS`
lines takes it from 0% to 33% and `the_lean_water` from a loss to a win.

Two process notes, since both cost more than the bug did. The population is the unit of
measurement, not a cell: the first probe followed `cells().iter().next()` five thousand ticks into
a mutating lineage and reported a fact about one arbitrary descendant. And every number quoted for
this genome before the last round was a single seed, which CLAUDE.md is explicit is not a result.
`tests/sleeper_probe.rs` holds all three probes.

### 6.5b What a night gate is worth, which is nothing, and the law that explains it

`genomes/nightjar.mm` is the genome that fix made writable: the ancestor plus a photosensor and a
gate that shuts the chloroplast below a light threshold. **It loses on every configuration
measured** — every eye size, every threshold, every night depth, every chloroplast size. Its best
result is a tie.

The measurement that settles the diagnosis is the one that went the wrong way. Holding the genome
and *darkening* the night, on the theory that `the_short_night`'s floor of 128 is an eighth of
daylight and not really night:

| night floor | ancestor | nightjar |
| ---: | ---: | ---: |
| 128 | 992, 978 | 987, 985 |
| 64 | 1023, 992 | 938, 935 |
| 16 | 1025, 983 | 931, 894 |
| 0 | 1023, 1001 | 905, 877 |

**A darker night makes it worse**, which is the opposite of what "not dark enough" predicts.

The law, and it is the useful output of the whole exercise:

> **A throttle gate pays when its input is absent, and loses when its input is merely low.**

`sleeper.mm` gates on carbon dioxide, which is either in the cell or is not; when it is not, the
chloroplast can fix nothing and shutting it costs exactly zero income, so the saved upkeep is
clear profit — 5 of 5 seeds in `the_lean_water`. Light is a continuum: below any threshold a
genome can name the chloroplast is still working, just less, so the gate always trades real
fixation for upkeep. No threshold fixes that, because the only light level at which shutting is
free is exactly zero and a triangle is at zero for one tick. The corollary is a design rule for
every dormancy gate after this one: **gate on a quantity that goes to zero, not on one that
fades.**

A second constraint, first met here: **a sensor must cost less than the decision it informs.** The
first draft's param-40 photosensor cost 28 `Q10` a tick *always*, against a param-60 chloroplast's
42 `Q10` a tick saveable *and only while dark*; it went extinct by tick 3,000. `read_sensor`'s
ambient-light path never reads `param`, so a photosensor's size buys nothing for that reading at
all — it is pure cost, and anything watching only ambient light should build one at param 0.

So `the_short_night` remains a producer monoculture, and §5's table stands — but for a better
reason than "no genome can see the night". A genome can see it now, and there is nothing there
worth waking up for.

## 7. The order of work, and why this order

> **Superseded by §10.15.** This order follows from §5.2, and §5 is a 10,000-tick reading of a
> curve that turns at t≈40,000 — so the premise it corrects *for* is itself an artefact. The
> library at 60,000 ticks already has the differentiation this order of work was written to go and
> build: the autotroph wins three worlds of twenty-two and the armed lineage nine. Items 1, 2 and
> 3 below have all since been done or measured and none of them was the constraint (§10.11 for the
> books, §10.12 for the price, §10.2 for light rivalry). Left standing because the reasoning is
> worth reading and because knowing *why* a sound-looking order was aimed at the wrong thing is
> the more useful half.

**This order was wrong in the first draft and §5 corrected it.** The draft put light rivalry first,
on the argument that it was the keystone and could invalidate everything below it. It went first, it
did invalidate something, and what it invalidated was itself. The corrected order follows from §5.2:
nothing about the *environment* can help a heterotroph until heterotrophy is an income.

**1. Give heterotrophy a real income, by internal digestion (§6.2).** Engulf into a held carrion
store in the vacuole; digest it internally over many ticks. One mechanism, four problems — ownership,
the substrate route, engulf/lysosome composition, and §6.1's peak-rate cap. This is now first
because §5 showed every environmental dial is neutral-to-harmful while a heterotroph's only real
income is its chloroplast.

**2. Then re-run the regime matrix.** The same experiment, unchanged, against cells that can
actually eat. The prediction to check is specific: the six worlds that already have a non-autotroph
winner should grow in number, and the hunter's zeros under rival light should come back. If they do
not, §6.2 was not the constraint either and this document needs a third revision.

**3. Then re-open light rivalry.** §2's mechanism is real and a world with no energy ceiling is
still wrong; it simply cannot be the *first* change. Once heterotrophs earn from food, thinning the
light should redistribute rather than uniformly cull — which is the thing §5.2 says it cannot do
today.

**4. Make the regime matrix an acceptance test.** A `Census` per (scenario × archetype), asserting
that no archetype tops every column. This is what `TrophicMix::is_monoculture` was reaching for and
could not express, and it is the statement the product actually wants: *the same physics, a
different answer in a different world.* It is deliberately after 1–3, because an acceptance test
written against today's numbers would lock in the world §5 just measured.

**5. Then swimming (§6.3), then multicellularity (§6.4).** Both are capabilities that pay nothing
until there is somewhere better to be and something worth specialising for.

**And take the vent seriously as the template.** §5.3's finding is that the two worlds which already
work are the two where the dominant strategy's income is *absent* rather than merely contested. That
is a stronger and cheaper lever than rivalry: a scenario that removes light entirely gets a
heterotroph world for free, today. Whether that generalises — a world that removes the *oxidant* and
gets fermenters, one that removes fixed nitrogen and gets diazotrophs — is untested and is the
cheapest experiment on this list.

**5. The flux counter, which is a product feature and not test infrastructure.**
`Ledger::convert(from, to, amount)` is the single chokepoint through which all nineteen
transmutation sites pass, and it currently throws the pair away and keeps a scalar. Keeping the
directed pair makes the carbon and nitrogen cycles *legible* — "the carbon in this water has been
through a body three times" is a sentence the microscope can put on the screen, and it is how a
fishtank teaches somebody what a carbon cycle is. It also makes the cycle testable at all, which
`nitrogen.rs`'s own `the_leak_is_off_until_somebody_has_measured_the_loop` is waiting for.

---

---

## 8. The guardrail

There is no fitness function in this codebase and there must never be one, so **no test here may
assert that a strategy is good.** The assertion is always comparative and always about place:

> the ranking differs by regime.

A hunter that loses in a bright still pond and wins in the dark is the result. A hunter that wins
everywhere is a bug of the same kind as a hunter that loses everywhere — both mean the world has
one answer and the scenarios are decoration.

The archetypes in §5 are also **labels the analysis infers, never an enum.** `mm_core::census`
attributes cells by descent from a founding cohort and reads their guilds off their organelle
loadouts; nothing in the engine knows what a hunter is, and a lineage that stops hunting stops
counting as one without anybody updating a field.

---

## 9. What this document does not settle

- ~~Whether rival light is enough on its own.~~ **Settled, and negatively.** §5.1: it is not, and it
  is worse than neutral — the hunter loses six worlds to it. The guess recorded here in the first
  draft was that the surplus it creates might be *space* rather than *food*; the measured answer is
  that it creates no surplus at all, because it thins every cell's margin proportionally and the
  heterotroph's margin is the thinnest. §5.2.
- **Why `seasons` becomes a 998-permille hunter monoculture under rival light**, from 545 permille
  under default rules, while the autotroph collapses from 396 to 1. It is the largest single move in
  the matrix and nothing here explains it. A seasonal light cycle interacting with occlusion is the
  obvious place to look.
- **Whether removing an input generalises the way removing light does.** §7's closing note: the vent
  works because light is absent, not contested. Nobody has tried a world with no oxidant, or no
  fixed nitrogen, and those are one scenario file each.
- **What a `u8` param should be replaced with**, if §6.1 needs the cap raised rather than
  side-stepped. `ECONOMY.md` §11.2 hit the same wall from the hoarder's side and did not resolve it
  either.
- **Whether the six-organelle ceiling is worth raising at all**, given §6.4's argument that
  multicellularity is the cheaper route. Raising it and building colonies are alternatives, not a
  sequence, and nothing here chooses between them.
- **`build_matter` is a flat mass gain with almost no upkeep attached**, so mass per unit of upkeep
  runs 37 at param 255 against 145 at param 1. Eleven slots of param-1 shells would buy some 143
  units of mass for about one unit of upkeep. That is a hole in the cost model rather than a
  strategy, it was found while sizing `engulfer.mm` and deliberately not exploited, and it wants
  looking at on its own terms.

---

## 10. The slide is a sediment, and most of the library is a monoculture by authoring

*Added after a day spent asking why the microscope is dull to watch. Six of the findings below
correct something already written here; two of them correct measurements that were right about a
number and wrong about what it meant.*

### 10.1 Nineteen of twenty worlds shipped holding one species

Fifteen scenarios named no `inhabitants` at all, so both front ends fell back to a lone
`ancestor.mm` — `seed_into` in `mm-app`, `seed_inhabitants` in `mm-cli`. That included
`predator_introduction.ron`, the world named for predation, and `the_vent.ron`, the world §5.3
calls the existence proof. Of the five that did seed, four seeded sixteen copies of one genome.
**`the_slow_gyre.ron` was the only world in the library with two species on it.**

So "the slide is a monoculture" was, for most of the library, the authored content and not an
ecological result. Seeded with five archetypes and censused by lineage, the same physics gives
the autotroph **6 wins out of 20**, the filter feeder 13, the hunter 1, and only two worlds at or
above 950 permille. `tests/regime_matrix.rs` is that harness — §5 quotes a table from one that
was never committed.

### 10.2 Turnover, not composition, is the axis watchability lives on

§5 evaluated every dial on *which archetype wins*. That is a fair question and it is not the one
a viewer asks. A slide can hold four archetypes in fixed proportions and be a photograph.
`tests/turnover_probe.rs` measures the other axis — deaths per million cell-ticks after settling:

```text
                     default rules   rival light
  soup                         65             0
  the_vent                    312         1,188
```

**Rival light freezes a flat world and animates a gradient one.** On the soup it produces *zero
deaths and three births in 25,000 ticks* — a literal photograph — while on the vent it drives
35,904 deaths and 36,980 births in 30,000 ticks at a standing population of 1,100. Same dial,
opposite effect, and §5.1's verdict on it is a fair reading of composition and silent on this.

### 10.3 A settled slide is division-locked, and that is why nothing can invade

190 divisions refused per birth; `pressure` at 3,856–5,188 `Q10` against a `split_pressure` of
1,024 for prey and predators alike. `tests/invasion_probe.rs` reads the three gates per cell and
the answer is `wedged` in **100% of samples across four worlds** — never `poor`, never `small`.

This is one fact with two faces. Nothing succeeding anything is why the picture is dull; no
vacancy for a newcomer is why a predator dropped into a mature slide "eats 125 cells and leaves 3
descendants". They are not separate problems.

### 10.4 §6.2b is wrong, and so was every measurement of the same shape

**The engulfer does invade.** §6.2b records it stalling at eleven cells, and
`tests/introduction_probe.rs` agrees — both stop at t≈28,000, which is inside the lag. Run to
220,000 on the same slide:

```text
   t=30,000    3,697 prey     17 predators        20 meals
   t=60,000    3,432 prey     93 predators       495 meals
   t=110,000   1,441 prey    678 predators     1,773 meals
   t=160,000       0 prey  1,447 predators     2,884 meals
```

Twelve engulfers eat 3,830 ancestors to extinction. The curve is flat then explosive — a long
wait for one predator to be un-wedged at the right moment, after which halving compounds — so
**any reading taken before t≈40,000 reports the lag and calls it the outcome.** That error is in
this document, in `introduction_probe.rs`, and in three conclusions drawn during the
investigation that produced this section.

It is not a trophic collapse: the predator carries a chloroplast like everything else (§5.2), so
with nothing left to eat it reverts to autotrophy and the slide re-jams at 115% area.

### 10.5 Every uniform scarcity kills the heterotroph first

Three independent instances, and it is now a rule about this engine rather than a coincidence:

| lever | what it did to the predator |
| --- | --- |
| rival light (§5.1) | hunter to zero on six worlds |
| a phosphorus ceiling | predator to one cell |
| a mass-proportional upkeep | predation from 73 meals to **zero** |

The mechanism is §5.2's, generalised: a uniform cost lands hardest on the costliest loadout, and
the heterotroph's is always the costliest. **Differentiation cannot come from a dial everyone
pays.** It has to come from *place* — a world where a strategy's constraint binds loosest — or
from a scale economy only one strategy enjoys.

### 10.6 Why the slide fills: it is bound by area, not by matter

At carrying capacity the soup's cells hold **3.6% of its structural carbon**. The rest is
dissolved and unreachable, because the slide runs out of room some thirty times before it runs out
of building material. `docs/CHEMISTRY.md` §6 had the number already — the knee is at 4–10 units a
square and every scenario ships at 400 — and the conclusion reached `NewWorld::default()` and
stopped there, deliberately, to protect comparability.

**But thinning the carbon is not the fix, and `the_scattering.ron` says why in its own header:**
*"A recycled resource cannot cap a population"* — respiration hands carbon dioxide straight back —
and structural carbon, the one input that does not come back, produces *a collapse rather than a
cap*: 16,591 cells at t=6,000 and 373 at t=30,000, with carbon falling 552M to 25M while sugar
rose to 11.1 billion. A population starving for bricks while sitting on four hundred times its
remaining carbon in a form it cannot build with. Light is the only limit that is neither recycled
nor consumed, which is what that scenario uses and why it holds 190 cells flat at 20k, 40k and
60k.

### 10.7 Cells shrink instead of thinning out, and it is a genome property

`ancestor.mm`'s `#divide` gene tests energy against 100 and **nothing else** — no mass gate
anywhere — so it splits the moment it can afford the copy and `SPLIT` halves it. In a rich world
that is invisible because `growth_pressure` and `split_pressure` freeze cells mid-growth at mass
~60: they are big because they are *stuck*, not because anything chose that size. Take the
crowding away and the genome's actual behaviour appears. Measured by building the missing gate in
(`tests/why_cells_shrink.rs`): a gate at 24 gives fewer, heavier, less-packed cells, and a gate at
48 is extinction, because carbon per cell also sets how big a cell can afford to *become*.

### 10.8 Size is a one-way trap, and shrinking is not the way out of it

Growth is one-directional — `growth_rate` moves cytoplasm into the body and nothing moved it
back; `dissolve_rate` leaks mass to the *water*, which is a loss, and `teardown_recovery` returns
what an organelle was built from. **So division was the only way a cell ever got smaller, and
division is refused to a cell that is wedged.**

`MetabolicRates::catabolism_rate` was built to open that and does not, which is the more useful
result. Unfloored it melts the slide — median mass 59 to 16 at `q10(1)/4` on a quiet soup, the
same "more, smaller cells" failure thinning the carbon produces — because a wedged cell that may
shrink without limit never stops: `pressure` counts its *neighbours*, and they are still there.
Floored at the mass its membrane is built for, the engulfer never catabolises at all (wall 200,
sitting at 183) and the predator gain falls from 543 cells to 122. **The 543 was the prey
shrinking and opening space, not the predator escaping anything.**

Nor would a size-relative gate rescue it: cells read four to six bottomed-out neighbours against a
gate of one, and a predator's radius advantage over its prey is about 1.6. The trap is not
escapable from inside. **A slide that is already jammed cannot be fixed for predators; the answer
is a world that does not jam** — which is what §10.6's light limit, and `the_scattering.ron`,
already provide.

### 10.9 What is genuinely absent, corrected

§9 asks whether removing an input generalises the way removing light does, and names two
candidates. **One of them is not a scenario file.** All four pathways in
`MetabolicChemistry::default` share oxidant 14 and waste 11 — the catalogue's own note calls that
what makes them "alternatives rather than four disjoint worlds" — so a slide without oxygen is not
a fermenter's world, it is a dead one. A world with no oxidant needs a pathway that uses a
different one, which is a chemistry change and not an authoring one.

The other is real and is now built. `scenarios/the_nitrogen_desert.ron` seeds dinitrogen in full
measure and fixed nitrogen at a **bootstrap allowance**, because a diazosome costs
`nitrogen_trace(1391)` — the largest nitrogen requirement in the catalogue — so the fixer costs
more of the thing it fixes than a mitochondrion or a chloroplast does, and a slide with none of it
simply deadlocks. Measured, that deadlock is real below 768 `Q10` a square: 130 cells, not one
diazosome, and every unit of nitrogen still in the water. At 1,536 — within one per cent of what a
param-24 diazosome costs — `genomes/fixer.mm` goes from 22% of the population to 45%.

It closes the gap and does not yet win, and the reason is worth keeping: only 25 diazosomes exist
among 1,292 fixer-lineage cells, so what the level currently selects for is *spending less
nitrogen* rather than *fixing more*.


### 10.10 §5.3's reading of the vent is wrong, and there is nowhere a chloroplast is dead weight

§5.3 calls the vent the existence proof and explains it like this: *"light is genuinely not on
offer, so the chloroplast everybody carries earns nothing and the lysosome is the only income in
the world."* **The first half is false and the second half does not follow.**

`genomes/ghoul.mm` is the test the library never had — `scavenger.mm` with the chloroplast build
removed and nothing else changed, so a comparison between the two measures one absence. In a
20,000-tick arena match under full light it is crushed 8 to 1,228, which is the control working.
Then, 60,000 ticks, sixteen of each seeded into the worlds where the chloroplast is supposed to be
worthless (`tests/dark_living.rs`):

```text
  world               cells    ghoul   scavenger
  the_vent              834        0         834
  the_black_smoker      843        0         843
  the_scattering          1        0           1
  soup                  894        7         887
```

**Zero, on both vent worlds.** Not level, not close — the chloroplast is worth as much there as it
is on the soup. The reason is geometric and obvious once looked at: `the_vent.ron` is a
`PointSource` with a half-life of eight squares, so it is not a dark world, it is a **small lit
disc with a large dark margin**. Nothing lives in the margin. Everything that lives, lives in the
light and photosynthesises.

So the vent's autotroph-zero column is real and §5.3's account of *why* is not. What that world
discriminates on is something other than the presence of light, and until somebody finds out what,
"take the vent seriously as the template" (§7) is advice resting on a mechanism that has now
failed its first direct test.

The consequence for this document's central complaint is worse than it looks. §2.5 says a
chloroplast is strictly dominant because light is free, which implies a world where light is *not*
free would break the ratchet. **There is no such world in the library.** Sixteen scenarios now
carry seeded communities and not one of them makes shedding the chloroplast pay, which means the
anti-complexity ratchet has no exception anywhere and cannot be authored around. It is an economy
problem after all, and §6.1's shape — "out of reach in one organelle, and no amount of tuning a
single number could have found it" — is the shape to expect the answer in.

### 10.11 An armed body is already affordable, and the books were read wrong

The four sections above chase why a spiker cannot make a living, and they were chasing something
that is not true. Seeded *into a community* rather than dropped into a settled one,
`tests/armed_price.rs`, 30,000 ticks, sixteen ancestors against eight of each armed genome:

```text
  price          world                    cells     auto  sentinel   hunter
  as shipped     soup                       692     429‰      570‰       0‰
  as shipped     photosynthesis_or_die      547       0‰     1000‰       0‰
  as shipped     the_vent                   936     991‰        8‰       0‰
```

**`sentinel.mm` wins the soup, takes `photosynthesis_or_die` outright, and loses the vent — at
the price the catalogue already ships.** That is §8's standard being met today: the ranking
differs by regime, and no dial was touched to do it.

The mistake was in reading `docs/ECONOMY.md` §1's table as a verdict. Those books are measured on
**one founder alone in a lit dish**, which is a world with nothing to hunt — so a predator's
weapon is pure cost there by construction, and its 25-to-45-per-cent deficit is the cost of an
option it has no way to exercise. Put prey in front of it and the option is worth more than it
costs. Generalising a solo measurement to a population is the same class of error as reading a
trajectory at one timepoint (§10.4), and it produced three wrong conclusions in a row: that
steering needed a gain, that a wound needed to feed the wounder, and that an armed body needed to
be made cheaper.

### 10.12 The expensive weapon is right, and the hunter column is why

The catalogue prices a spike so that *holding it out* dominates the bill — `hunter.mm` pays 640 a
tick against a gross of 1,200 — and the temptation is to read that as the fault. It is the
feature. Sweeping the price down, the same three worlds:

```text
  price                 soup                  photosynthesis_or_die       the_vent
                     auto  sent  hunt         auto  sent  hunt         auto  sent  hunt
  as shipped         429‰  570‰    0‰           0‰ 1000‰    0‰         991‰    8‰    0‰
  hold /16           107‰  892‰    0‰           0‰ 1000‰    0‰         935‰   64‰    0‰
  hold /64 carry /4  237‰  762‰    0‰           0‰ 1000‰    0‰         865‰  134‰    0‰
```

Two things, and the second is the interesting one.

**Cheapening it breaks the guardrail.** The sentinel goes from 570 to 892 permille on the soup and
climbs on the vent, which is the ranking flattening toward "the hunter wins everywhere" — §8 calls
that a bug of the same kind as losing everywhere.

**And `hunter.mm` is at zero in every world at every price, including a sixty-fourfold discount.**
It carries the spike permanently extended, with no sensor to say when that is worth doing and no
lysosome to eat what it kills. So the expensive use-charge is doing exactly what a use-charge
should: it makes *discrimination* worth buying, and no discount rescues the cell that does not
discriminate. `sentinel.mm` pays some 247 a tick for a touch sensor and a badge and thereby avoids
the hunter's 640 — that trade is the whole design, it is priced correctly, and it wins.

So the outstanding problem is not affordability and never was. **An armed lineage wins when it is
seeded and dies when it is introduced**, and that difference is §10.3's division lock, not its
books.

### 10.13 The stalker is not over any ceiling — its senses have nothing to do

`stalker.mm` is at zero on every world even when *seeded* alongside the ancestor, where
`sentinel.mm` takes 663 and 992 permille. The tempting reading is `docs/ECONOMY.md` §12.1's
organelle ceiling, since the stalker carries ten organelles and that table records ten as a
population of zero. **That reading is wrong and worth writing down as wrong**, because the
loadout count is a coincidence: §12.1 stacks *matched chloroplast-and-mitochondrion pairs*, and
what kills them is peroxide — "three mitochondria make three times the exhaust". The stalker has
**one** mitochondrion. It never meets that wall, and `tests/stalker_probe.rs` shows it alone on a
lit slide reaching 644 cells and still climbing. It is not poisoned and it is not unbuildable.

It is outcompeted, and §2.4 said why before it was built: *"motility is nearly free, and nearly
useless, because on a uniformly lit slide there is nowhere better to be."* The stalker pays about
120 `Q10` a tick more than the sentinel for a photosensor, two cilia and the longer nucleus that
carries the code to drive them — and on a packed slide the prey are already touching it. There is
nothing to see and nowhere to swim. The sentinel buys the one sense that pays at contact range,
a touch sensor, and stops there.

Which predicts the exception, and it holds — thinly. On `the_scattering.ron`, where an ancestor
settles near 190 cells on 65,536 squares and food has to be *found*, the ordering reverses:

```text
  world                cells     auto  sentinel  stalker
  soup                   559       0‰     1000‰       0‰
  the_scattering          50     980‰        0‰      20‰
```

**The stalker is the only armed genome that persists where searching is the problem.** It is also
twenty permille of fifty cells — one cell against none — so this is a direction and not a
finding, and the population itself is that scenario's own warning coming true: *"this world sits
close enough to the cliff that adding predators may push it over rather than establish an
ecology."*

So a stalker wants a world that is sparse enough for eyes to pay and rich enough to carry a
predator, and the library has nothing in between the soup and the cliff. That is a scenario to
author, not a genome to fix or a price to change.

### 10.14 The far sight, built — and it is a capability nothing yet has a use for

§10.13 ended by asking for a world sparse enough that eyes pay, and §6.3 records why the one
genome with eyes cannot use them: *"`em_range` is six squares. Started twenty squares out, this
genome reads a gradient of exactly zero and sits perfectly still."* `the_scattering.ron` settles
near 190 cells on 65,536 squares — a mean spacing around nineteen — so the world where sight
should matter puts every cell three times outside its own sight radius.

Raising `em_range` cannot fix that. The near sense is a **scan**: `neighbours::glow_reading` walks
every cell in a box of side `2·range+1`, so its cost grows with the square of the range and with
how crowded the slide is. Six squares is a cost limit, and `SPEC` §17.9 says so — *"small enough
that a slide where everything is watching does not stall"*. Six to twenty-four is sixteen times
the scan on every cell with an eye, every tick.

**So ISA 16 adds a second sight that is a lattice rather than a scan.** `mm_core::glow` divides
the slide into eight-square blocks holding summed emission per band; a long reading walks the
*blocks* in reach rather than the cells, so its cost stops depending on the crowd. It is filled by
`CellArena::clear_emission`, which already walks every cell once a tick at the one moment their
emission is the completed figure the sense phase has just read — **one add per cell per band and
no new traversal.** Readings 9–14 on the photosensor, appended exactly as ISA 15 appended 3–8, in
the same units and the same order so the four instructions that steer by one steer by the other.

The trade offered is not "cheaper", it is *different*: near resolves a direction to the cell out
to six squares, far resolves one to the block out to thirty-two. A light-sensitive patch against a
compound eye.

**And it changes nothing.** `genomes/stalker.mm` now sums both gradients per axis, and:

```text
  far sense    world              cells     auto  sentinel  stalker
  off          soup                 574       0‰     1000‰       0‰
  4 blocks     soup                 586       0‰     1000‰       0‰
  off          the_scattering        49    1000‰        0‰       0‰
  8 blocks     the_scattering        49    1000‰        0‰       0‰
```

Zero on and zero off, and `the_scattering` holds forty-nine cells of which none is armed. The
stalker is not there to use its new eyes: at 232 lux an upkeep of 617 cannot be paid, so it dies
before perception is the question. That is consistent with the steering sweep, which found that
amplifying the near signal sixty-fourfold moved the outcome not at all — perception was never the
binding constraint, and this is the **fourth** mechanism to establish that from a different angle
after internal digestion, a steering gain and a feeding wound.

**§6.3 warned about exactly this and the warning was earned.** Of the motility fix it says:
*"Fixing it before fixing §2 would be fixing a capability nothing has a use for."* Sight is now in
the same position as swimming: repaired, tested, and waiting on a world that can carry a predator
*and* space it out. Neither exists in the library, and §10.13 is where that has to be built.

Left **on** by default nonetheless, which is a different judgement from the five rates §10.8,
§10.12 and their neighbours leave at zero. Those are prices that move every world; this is a
reading a genome may choose to take, it costs no traversal, and no shipped genome's behaviour
changes because none of them read a photosensor index above 8. A capability with no user is not
the same thing as a dial with no effect.

### 10.15 The library was already differentiated, and §5's matrix is a transient

The same harness, the same five archetypes, the same seeding, run twice at different lengths:

```text
                       auto   scav   hunt   filt  engulf   monocultures
  10,000 ticks            6      0      1     13       0    2 of 20
  60,000 ticks            3      0      9     10       0    4 of 22
```

**The hunter goes from one world to nine and the autotroph falls from six to three.** The window
is the only material variable — `regime_matrix` seeds its own community through
`World::place_community`, so the scenario-seeding of §10.1 does not touch it; every engine rate
added this round is defaulted off but `far_sight`; and the archetype standing for "hunt" is
`sentinel.mm`, which carries no photosensor and so cannot be reading it.

So **the ranking differs by world, and comfortably**: no archetype wins more than ten of
twenty-two, and the four monocultures split two to the predator and two to the autotroph. §8's
standard is met by the library as it stands. The differentiation this document was written to go
looking for was already there.

What was hiding it is the thing that has now produced five wrong readings in a row. §5's matrix —
the table §7's whole order of work rests on — is **10,000 ticks**, and so are §5.1, §5.2 and
§5.3. At that length a predator is still in its lag: §10.4 traced an engulfer sitting at a dozen
cells until t≈40,000 and then taking a slide of 3,830 ancestors to extinction by t=160,000, and
§10.14's sentinel is at 159 permille at t=20,000 and 1000 at t=80,000. Every "the autotroph wins
everything" reading in this document was taken before the predators turned.

`docs/ECONOMY.md` §1's books are the same error in the other axis: measured on **one founder alone
in a lit dish**, a world with nothing to hunt, which is why they price a weapon as pure cost
(§10.11). Between them, a solo measurement and a short one, they are why four separate mechanisms
were built this round to fix a problem that was mostly an artefact of how it was being looked at.

**The rule this leaves behind, and it is the useful output of the whole exercise:** in this engine
an ecological reading is not a number, it is a *curve*, and predation's curve is flat and then
explosive. Nothing about a predator can be concluded from a single sample before t≈60,000, and
nothing about a loadout can be concluded from a cell that has nobody to eat.

### 10.16 `seasons` crashes by 97% and recovers, and the second winter is nothing like the first

The 60,000-tick matrix reports fourteen cells on `seasons.ron` and it looks like a world dying.
It is not: `winter_day` is **224**, which is exactly the floor `the_scattering.ron` measured as
survivable — 232 lux holds 190 cells and 176 holds two — and midnight is zero. Winter there is
meant to be very nearly lethal, and t=60,000 of a 96,000-tick year is the bottom of one. Traced
over two full years instead of sampled once:

```text
   tick  year%    pop  genomes   pred
  40000    41%   1652      168      1
  48000    50%     43       36      0     <- midwinter, year one
  72000    75%    324       58      0
  96000     0%   3130      237      0     <- midsummer
 144000    50%   2417      247      0     <- midwinter, year two
 192000     0%   3854      325      1
```

**A 97% crash and a full recovery, twice**, and that makes it the most dynamic world in the
library — M8's third acceptance test asks `the_long_dusk` for a crash the timeline can report, and
this does it on a cycle.

Two readings worth more than the crash itself.

**The second winter is not the first.** 2,417 cells at midwinter against 43, with 247 distinct
genomes through the trough against 36. Something in the population is surviving a winter it did
not survive the first time, which is adaptation across a seasonal cycle and is the only result in
this document that is about a lineage *learning* rather than about a price.

**And a season is a filter.** The armed lineage is at 793 cells at t=8,000, gone by t=48,000, and
between zero and one for the next 170,000 ticks. The crash removes the costliest loadout and the
world stays autotroph-only for ever after — §10.5's rule delivered by a winter instead of a dial,
and a caution for anybody who reads "the hunter wins nine worlds" as settled: nine of those
readings are 60,000 ticks long and this one shows what a longer one can do.

*Recorded also because flagging this as a regression was a fifth instance of the error this
section is about. A curve read at one point.*
