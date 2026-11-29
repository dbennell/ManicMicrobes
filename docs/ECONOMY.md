# The economy, measured — and why every road leads back to the autotroph

An audit of what a cell earns, what it pays, and what it is competing for, prompted by the
observation that every shipped genome ends up doing the same thing: build a chloroplast and sit
still. The observation is correct, the reason is not the one the design assumed, and the fix is
not in the price list.

Everything below is measured by `crates/mm-core/tests/economy_probe.rs`, with mutation off, on
`soup.ron`'s chemistry. Run it with

```
cargo test --release -p mm-core --test economy_probe -- --ignored --nocapture --test-threads=1
```

`Q10` energy per tick throughout; 1024 `Q10` is one energy unit.

---

## 0. Where this stands, for whoever comes back to it

> **Economy 2 ships now, and §20 is the account.** Everything from §1 to §19 measures economy 1,
> which is frozen in `crates/mm-core/economies/1.ron` and is what the mechanism tests still run on.
> Its findings are why economy 2 is what it is — a kill feeds the killer, a pinned cell can be
> swallowed, a founder is what its genome makes it, a mitochondrion has room only food can fill,
> and a jam costs the jammed — but its *numbers* describe a world that no longer ships.

This document has grown by measurement, and several of its later sections **correct earlier
ones**. Read this page before trusting anything below it.

### What is settled

* **Respiration is the only income, and its rate depends on one organelle** (§1). No entry in the
  catalogue but the mitochondrion appears in the income expression, so every other organelle can
  only ever move the upkeep column. This is the finding everything else turns out to be a face of.
* **The carrying capacity is spatial, not economic** (§3). A saturated soup has eaten 8% of its
  structural carbon and refuses thirty divisions a tick for want of room.
* **Organelles are not too dear** (§9a). Scaling the whole catalogue from a quarter to double
  changes the evolved loadout not at all, and changes a matched pair's share by about 5%.
* **Light is not scarce anywhere the library measures** (§5), and making it scarce is the only
  dial that moves which strategy wins (§9).
* **A fat prey is worth 240% of a division to its killer, by `EAT` alone** — `apply_deaths`
  returns the whole cytoplasm to the square before any of predation's lossy arithmetic applies.
* **A current costs a slide almost all of its population** (§15.2). `the_drift.ron` carries 60
  cells; the same slide in still water carries 2,249, and `soup.ron` carries 1,072 on less than
  half the area. Whatever else that world measures, it measures it on a population two orders of
  magnitude below the rest of the panel.

### What has been corrected, and where

| do not believe | believe instead |
| --- | --- |
| §2, "the ranking is upkeep upside down" | §2a — that was one world. Across five, the median contender moves 536 of 1000 |
| §6, "the `#feed` genes eat on a timer and swell the cell" | §6a — it is oxygen from a chloroplast bigger than its mitochondrion. §6b is what happened when it was fixed |
| §10a, "re-cut `seasons` first" | §11 — the winter already thins rather than culls, and the hoarder's death was never about it |
| §10, "dimming the light comes first" | §11.4 — nothing can afford to get fat in the dark, so the cost side has to move first |
| §12.1, "the earning pair cannot be stacked" | fixed. A lysosome is now catalase; see below |
| §4b, "not the cost of swimming — motility is nearly free and nearly useless" | §14 — the cost is right and the rest is not. Below 192 `Q10` of thrust a cell was driven *backwards* by its own wake, and every cilium in the library was under it. **Fixed in §14.7** |
| §12.3, "the sensors and cilia work, and have been judged on the wrong slide" | §14.4 — half withdrawn. `drifter.mm`'s 927‰ in the drift was its cilia holding station against the current with their backwash, not swimming. Every motility number in this document predating §14.7 is about a body that could not move forward |
| **any payoff or "best share" figure taken before §15** | §15.1 — a world that killed both lineages scored 500 and the gate counted it. Five of eleven contenders were passing payoff on a world that had wiped them out, and the organelle table inherited the same 500s |
| **`parasite.mm` "wins by parasitism"** | §16.4 — it has never injected anything. Its advantage was forced junctions squatting other cells' slots, and the forced-join penalty was priced under the budget of the only genome that paid it |
| **"the worlds are fine, it is the prices"** | §16 — four new kinds of scarcity moved exactly one organelle above the payoff floor, and the reference still wins 78 of 92 matchups. §1 cannot be routed around by scenario design |
| **§11, read as "the hoarder loses the storage contest"** | §16.2 — it has never survived a night at any period or floor, while a dearer battery-less body survives all of them. There has been no contest |
| **`CHEMISTRY.md` §6's carbon table** | §16 — the cliff moved with the tempo pass. 10 units a square was 1032 cells and is now 559; 4 was 347 and is now 15 |
| **§2a's `drift` column, and any gate reading that used it** | §15.2 — that world carries sixty cells against its own still-water 2,249, so two identical lineages drift apart neutrally. Its bout is now 3,000 ticks, and its founders start inside the channel rather than outside it |

### What has landed in the code

* **`sentinel.mm` and `stalker.mm` draw their weapons** (§4a). They never had, in any run, because
  their kin check reads an unbadged cell as an empty square.
* **`hoarder.mm` builds two granules** (§11.2). One could not exempt enough solute to keep the
  cell alive, because a vacuole's `param` is a `u8`.
* **A lysosome decomposes the cell's own peroxide** (§12.1). This was named in a comment in
  `metabolism.rs` and never built, and it was the wall that stopped any cell carrying more than
  two mitochondria.
* **A cilium no longer swims its cell backwards** (§14.7). Its reaction stopped accumulating, and
  a cell stopped being carried by the part of the water that is its own wake. `drifter.mm` went
  from −8.5 squares in 600 ticks to +121.5, and an anchored ciliate still reads the current it is
  making, so a cilium is a pump and a propeller rather than one or the other.
* **Six parameters reach the state hash** that did not, and a guard enumerates the config so it
  cannot happen again.
* **The payoff gate stopped counting worlds that killed the contender** (§15.1). A bout both
  lineages died in returns the "nobody won" sentinel, and `Row::best` was taking a plain maximum
  over it. Six of eleven contenders fail payoff now where one did.
* **A forced junction costs sixteen times what it did** (§16.4). The old penalty and *zero* gave
  the same answer, so consent was economic only on paper. `parasite.mm` goes 958 to 578 and its
  entire advantage turns out to have been junction-squatting — it has never injected anything.
* **Four worlds that ask something the library never asked** (§16): matter binding before space,
  a night on the scale of a life, light as a gradient in space, and a tide. Two needed no engine
  work — `DayNight` and `Directional` had been in the code since M1 with no scenario using either.
* **`CurrentField::Tidal`** (§16), the first current that is a function of time. `refresh_velocity`
  had to learn that a current can vary: it wrote the prescribed field once on the reasoning that a
  current does not depend on the tick, which was true of every variant before this one.
* **Upkeep answers to the throttle** (§17). An organelle turned down costs less to keep, so a cell
  in the dark can cut about a third of its bill instead of paying full price for machinery it
  cannot use. Five types qualify and the audit of why only five is the substance of it. This is
  also the last of `events::Occurrence`'s sixteen to get a mechanism — dormancy had been declared
  and undetectable since M5.
* **`drift`'s bout is 3,000 ticks and its lanes are inside the channel** (§15.2). The first is
  what lets the fairness control pass at full length — the world is a sixty-cell population whose
  mirror random-walks, not a slide with a better half. The second is so that the column measures
  the walls and the detritus it advertises.

### The open questions, in the order they matter

1. **A second income source, and it now outranks everything else** (§16.3). Nine worlds, four of
   them built to reward machinery the autotroph does not carry, and the reference still wins 78 of
   92 matchups. Scenario design cannot route around §1: until an organelle other than the
   mitochondrion appears in the income expression, the cheapest sufficient body wins wherever it is
   put. Lysis on the spike's free `control[1]`, and a wound that leaks.
2. **`hoarder.mm` cannot survive a night** (§16.2), at any period or floor, while a dearer
   battery-less body survives all of them. The vacuole's economics are unmeasured rather than
   measured-and-bad, and the genome is what to fix.
3. **Does specialising lose because the world is packed?** With catalase, a metabolic specialist
   survives at depth 3, 4 and 6 — and its share *falls* with depth: 365, 294, 230, 221. The
   hypothesis is §3 returning: `radius` goes as the square root of mass, a fifteen-organelle cell
   takes more area, and a share counted in cells falls by construction. **This is unmeasured**, and
   `the_lean_water` (§16) is now the slide to measure it on, because it is the one world where the
   limit is not area. If it holds, a space-bound world always rewards "small and numerous".
4. **`read_sensor` has no junction-port arm** (§16.4), so no genome can tell whether it is joined,
   `parasite.mm`'s infection half is dead code and SPEC §8.2's conjugation channel is unreachable
   from the ISA. One match arm, and it unblocks a whole strategy class.
5. **The sensor trio, on bodies that can move** (§16.1). Cilium 280, chemosensor 176, photosensor
   280, unchanged by a world with a gradient in it. §14.7 repaired the engine after every motility
   number in this document was taken, and the genomes have not been rewritten against the fix.
   `the_shallows` is built and waiting for them.
6. **Price the vacuole on what it holds rather than how large it is** (§11.4). Below the two items
   above now: §16.2 says its economics have never been measured, so pricing it would be tuning
   against a genome that cannot survive the test.
7. **Why does a current cost `the_drift.ron` 97% of its population?** (§15.4) Sixty cells against
   the same slide's 2,249 in still water. `the_tide.ron` carries 2,222 with a reversing flow, which
   narrows it: whatever it is, it is one-way transport rather than moving water as such.

### What §14 adds, and it is the largest thing outstanding

**Nothing in this engine has ever swum forward.** A cell producing under 192 `Q10` of thrust is
driven backwards by the wake it makes, because its thrust reaches it through a dragged velocity
and its own reaction reaches it through an undragged drift that accumulates sixteenfold first.
Every cilium in `genomes/` is under that threshold, `drifter.mm` included, and `IMM` cannot push
the number that would clear it. In a crowd the first cilium returns 3% of its open-water speed and
the third returns 67%, so the gradient into motility is convex where evolution needs it concave.

This displaces the ranking above rather than joining it, because motility is upstream of most of
it: the pursuit predator, the bloodhound, the pack hunter and the ram feeder in §8 are all
strategies that have to get somewhere first, and none of them has ever been tested on a body that
could.

### How to run any of it

```
cargo run -p mm-cli --release -- balance          # the panel, and its fairness control
cargo test --release -p mm-core --test balance -- --ignored --nocapture
cargo test --release -p mm-core --test economy_probe -- --ignored --nocapture --test-threads=1
```

The gates live in `tests/balance.rs`; the measurements behind this document live in
`tests/economy_probe.rs`. Both are `#[ignore]`d, because a probe answers a question once and an
acceptance test guards an answer forever, and only the second kind belongs in the default run.

---

## 1. The finding, in one line

**Respiration is the only income in the engine, its rate depends on one organelle, and every
other organelle is a pure cost.**

```text
    income  =  respiration_efficiency  ×  throughput_per_param  ×  Σ mitochondrion param
            =  0.75 × 64 × param
```

Nothing else anywhere adds to `cells.energy`. A chloroplast makes *matter*; a lysosome makes
matter; a filter makes matter; `JXFER` moves energy between cells but creates none. All of that
matter becomes energy only by going through a mitochondrion, at a rate the mitochondrion sets and
the supply does not.

So the books of every shipped organism have the same top line. Measured, one founder alone in a
lit dish after 900 ticks:

| genome | fix | burn | gross | upkeep | thrust | spike | **net** | loadout beyond the ancestor's |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `ancestor` | 3840 | 3200 | 2400 | 460 | 0 | 0 | **1940** | — |
| `mutator` | 3840 | 3200 | 2400 | 460 | 0 | 0 | **1940** | — |
| `oscillator` | 3840 | 3200 | 2400 | 508 | 0 | 0 | **1892** | oscillator(32) |
| `parasite` | 3840 | 3200 | 2400 | 548 | 0 | 0 | **1852** | nucleus 48, touch(12), junction port(12) |
| `scavenger` | 3840 | 3200 | 2400 | 568 | 0 | 0 | **1832** | lysosome(90) |
| `reflex` | 3840 | 3200 | 2400 | 576 | 0 | 0 | **1824** | nucleus 48, cilium(40), touch(12) |
| `hoarder` | 3840 | 3200 | 2400 | 676 | 0 | 0 | **1724** | vacuole(200) |
| `sponge` | 3840 | 3200 | 2400 | 681 | 0 | 0 | **1719** | holdfast(200) |
| `predator` | 3520 | 3200 | 2400 | 809 | 0 | 20 | **1571** | nucleus 56, spike(80), lysosome(70) |
| `sentinel` | 3520 | 3200 | 2400 | 897 | 0 | 0 | **1503** | nucleus 64, spike(80), lysosome(70), touch(40) |
| `marble` | 3840 | 3200 | 2400 | 950 | 0 | 0 | **1450** | membrane 255, vacuole(12) |
| `stalker` | 3520 | 3200 | 2400 | 1137 | 5 | 0 | **1258** | nucleus 80, photosensor(24), spike(80), 2×cilium(60), touch(24), lysosome(70) |
| `hunter` | 3840 | 3200 | 2400 | 662 | 0 | 640 | **1098** | spike(80), half extended |
| `drifter` | 3200 | 2560 | 1920 | 804 | 38 | 0 | **1078** | nucleus 64, chemosensor(60), 2×cilium(80) |

`fix` and `burn` are matter a tick — what the chloroplasts can photosynthesise in full light and
what the mitochondria can respire. `gross` is the energy the second of those recovers.

The `gross` column is a constant. `drifter` is the only genome that differs, and only because it
built a smaller mitochondrion. Every other column is a bill.

And there is a second thing in that table worth stopping on. **Every shipped genome fixes more
matter than it can burn** — all fourteen of them, most at 3,840 against 3,200. The library's
uniform habit of building a `param 60` chloroplast beside a `param 50` mitochondrion means every
cell in it produces a surplus of sugar and oxidant it can never consume, at 640 `Q10` a tick, and
`cell_step`'s photosynthesis arm writes that surplus into the cytoplasm with no capacity check.
It is free solute by construction, and §6 is what happens to it.

**That is the whole balance problem.** The catalogue prices capability and never pays for it, so
the fitness gradient over loadouts points in exactly one direction: shed organelles. It is an
anti-complexity ratchet.

And it is not a tuning error. No reprice of `OrganelleCatalogue::balanced` can fix it, because no
entry in the catalogue except the mitochondrion appears in the income expression at all — every
other organelle can only ever move the `upkeep` column. What a rebalance has to change is which
terms are in the expression, which is a mechanism change and is what §10 is about.

---

## 2. The race, and it goes strictly by upkeep

Sixteen founders of each genome on one slide, 20,000 ticks, mutation off. `mm-cli match` and the
probe's own two-lineage slide agree to within a few per cent, and the result is side-independent
(`the_two_halves_of_the_slide_are_worth_the_same` is the control).

| challenger | challenger | `ancestor` | challenger's share |
| --- | ---: | ---: | ---: |
| `sponge` | 326 | 536 | 38% |
| `scavenger` | 367 | 632 | 37% |
| `hoarder` | 265 | 775 | 25% |
| `sentinel` | 230 | 709 | 24% |
| `stalker` | 33 | 1034 | 3% |
| `drifter` | 21 | 1058 | 2% |
| `predator` | 11 | 1055 | 1% |
| `hunter` | 3 | 1036 | 0.3% |

Nothing beats the ancestor. The ordering is the upkeep column of §1, upside down, with one
correction for body size. There is no strategy here — there is a single scalar, "what does your
body cost", and the ranking is its reciprocal.

That is more literally true than it looks: §4a establishes that `sentinel` and `stalker` never
extend a spike in any of these runs, so two of the four armed rows are not predation losing, they
are autotrophy carrying luggage.

Note also that challenger plus ancestor is roughly constant at 1000–1070 in every match. The two
lineages are dividing a fixed quantity, and §3 says what it is.

### 2a. And that ranking is not universal — the panel says so

**This table was taken on one world.** `mm-cli match` plays on `arena_scenario`, which is uniform
light, still water and food everywhere — `soup.ron` in all but name. Every conclusion in it is a
conclusion about the control condition, and reading it as "nothing ever beats the ancestor" was
generalising from a single slide. The panel in `mm_core::balance` runs five, and it disagrees:

```text
                  soup   thicket      dusk   seasons     drift     best  spread  wins
     drifter       19       211         0*        0       927       927     927     1
     hoarder      132       467         0*        0*      303       467     467     0
      hunter        8         1         0*        0*        0*        8       8     0
      marble        9       340         0*        0*       17       340     340     0
  oscillator      385       456       417       244       637       637     393     1
    parasite      574       367         8         0*     1000      1000    1000     2
    predator       20        11         0         0*      263       263     263     0
   scavenger      387       429       350         3       539       539     536     1
    sentinel      315       273       326         0*      733       733     733     1
      sponge      333       433       332         0*      692       692     692     1
     stalker       57         0         0*        0      1000      1000    1000     1

fairness control:  soup 518   thicket 502   dusk 501   seasons 481   drift 516  — all level
```

The `spread` column is the correction. `drifter` is 19 in the soup and **927** in the drift; a
swimmer is a passenger in a still dish and the best thing on the slide in a current. `stalker` goes
57 to 1000. **The median contender's fortunes move by 536 of 1000 across the panel**, against a
floor of 100, and three different genomes are best in at least one world. The economy is not the
one-axis contest §2 describes; the *soup* is.

That is worth saying plainly because it changes what the rebalance is for. The problem is not that
strategies cannot pay — several can. It is that **the world every result in this project is
measured on is the one world where none of them do**, which is §5 and §3 arriving together.

Two cautions on the numbers above. They are a single seed for the contenders (the fairness control
gets three, by `MIRROR_SEEDS`), so an individual cell is noisy and only the shape is safe to read.
And `drift` inflates everything, because the reference is a sessile autotroph in a current and
copes badly there — a high share in that column is partly the ancestor losing rather than the
contender winning.

---

## 3. What the slide actually runs out of, which is none of the things it was built to run out of

`ancestor.mm` on `soup.ron`, run to saturation:

```text
   tick   cells  C in body  C in cyto  C in water   refused   med E  med solute
   6000    1034      58793      66091     1386425        34    2024         308
  12000    1049      59398      67090     1383468        29    1602         285
  20000    1063      59908      68023     1379363        31     104         269
  24000    1061      59676      67904     1378815        37     102         269
```

* **Not matter.** 128,000 units of structural carbon are in cells and 1,379,000 are still
  dissolved in the water. The population has consumed **8%** of the one resource the design calls
  conserved and limiting.
* **Not energy.** Every cell is running a five-fold surplus over its own upkeep.
* **Not light.** See §5.
* **Space.** Thirty divisions a tick are refused by `split_pressure` — a cell with nowhere to put
  a daughter. The carrying capacity is a *packing* number, and the two-lineage totals in §2 are
  constant for the same reason.

So the world is a zero-sum contest over area, and the winner of a contest over area is whoever
turns matter into daughters fastest, which is whoever carries least. §1 and §3 are the same
finding arriving from two directions.

The median cell energy falling from 2024 to 102 as the slide fills is the population converting
its entire surplus into division attempts, most of which are refused. A saturated slide is a
thousand cells all spending everything to try to breed into a space that does not exist.

---

## 4. Why there is no mobile hunter, precisely

Five separate mechanisms each independently prevent it. Fixing any four leaves it broken. The
fifth is a bug in two genomes rather than a property of the engine, and it is §4a.

**1. A kill cannot beat sunlight, because both go through the same pipe.** Measured, following a
corpse the whole way:

```text
   prey mass 30  →  carrion 15  →  sugar 9  →  7,672 Q10 usable
                    (½)            (⅔)         (×0.75 respiration)
   = 3.2 ticks of one mitochondrion's output, 37% of one division
```

An autotroph's mitochondrion is *already* saturated by its own chloroplast — a `param 60`
chloroplast fixes 3,840 `Q10` of sugar a tick and a `param 50` mitochondrion can burn 3,200 of it. `predator_probe` measured the consequence and it is worth
restating because it is the whole argument: carrion placed directly under a predator raised its
internal sugar from 3–17 units to 64–75 and the energy trace was **bit-identical**. Food it
cannot burn is not food. A predator gains nothing from eating unless it first gives up
photosynthesis, at which point its ceiling is the same 2,400 and it has to work for it.

**2. The weapon costs more than the prey is worth.** A spike at `param 80` held fully out costs
`spike_upkeep × extension` = **1,280 `Q10` a tick**, which is 53% of the gross income of a
standard body, on top of 202 a tick to carry the organelle. A kill at 37% of a division must
therefore arrive every six ticks to pay for the weapon alone, and takes four to five ticks of
sustained contact to make.

**3. The meal lands where the victim died.** `apply_deaths` deposits carrion on the victim's
square; `ecology::step` lets a lysosome digest only the square its own cell is standing on. A
predator kills what it is next to. The killer has to walk onto the corpse before the deposit
spreads, and carrion diffuses at `Q10/64` — deliberately, so that a corpse stays where it fell
and is worth swimming to. The design got the mechanism right and put the reward on the wrong
square.

**4. A predator kills its own children.** A spike damages everything within reach, at no extra
cost, and a daughter is born inside her mother's reach. `predator.mm` had to turn its weapon down
to a sixty-fourth to have descendants at all — which is why its `spike` column in §1 reads 20 and
`hunter.mm`'s reads 640. `sentinel.mm` is the fix (a badge and a touch sensor, so the spike goes
away when the nearest thing is kin) and it is the best-performing armed genome by a factor of
twenty.

### 4a. And two of the four armed genomes never draw

This was found by a coincidence in §9 — `spike_upkeep` at an eighth of its value produced
bit-identical populations over eighty thousand ticks, which can only happen if the cost was never
charged — and then measured directly. Eight hunters among eight `ancestor.mm`, 8,000 ticks:

```text
      genome   cell-ticks with a spike out   wounds dealt   badges worn
  stalker.mm                             0              0   {0, 211}
 sentinel.mm                             0              0   {0, 210}
 predator.mm                       562,283      1,323,456   {0}
   hunter.mm                        37,004          7,032   {0}
```

**`sentinel.mm` and `stalker.mm` have never wounded anything.** Not once, in any run. Their badges
are set correctly — 210 and 211 are being worn — so `#dress` works and the kin recognition is
reached. The fault is one instruction in `#watch`:

```text
        IMM     3
        IMM     7               ; the nearest one's badge
        OGET
        DUP
        JMPZ    kin             ; nobody in reach
```

"Nobody in reach" is encoded as *a badge of zero*, and the genome's own header explains why the
test is there: without it, a solitary cell reads zero, finds it differs from its own, and arms
permanently against open water. But **an unbadged cell also reads zero**, and `place_founders`
gives every founder `badge: 0`. So the guard against menacing nothing is also a guard against
attacking anything that has not chosen a badge, which is every other genome in the library.

Two consequences, and the second is the larger one.

* The §2 race is even more purely a cost contest than it looks. `sentinel` at 24% and `stalker` at
  3% are not predators doing badly; they are heavy autotrophs carrying weapons they never draw,
  and their ranking is their upkeep and nothing else.
* **Badge-zero is not a safe sentinel value**, because it is the default for every cell the engine
  seeds and it collides with "no reading". `TouchReading` needs to distinguish "nobody there" from
  "somebody wearing nothing" — either by a separate contact count (reading 0 already reports
  `contacts`, so the genome fix is available today) or by making the absence read as something no
  badge can be.

### 4b. What is *not* the reason

Measured, so that nobody spends a week re-deriving it.

* **Not the instruction budget.** A full pass of every shipped genome takes 4–8.4 ticks
  (`stalker.mm`, the longest at 591 bytes, is 134 instructions = 8.4 ticks). A cell steers several
  times per square travelled. The control loop is not the bottleneck.
* **Not the cost of swimming.** Two cilia at `param 80` at full power cost 160 `Q10` a tick, under
  7% of gross. Motility is nearly free. It is also nearly useless, because on a uniformly lit,
  uniformly fed slide there is nowhere better to be.

  **The second sentence is right and the third is not the reason — see §14.** That measurement was
  taken on one cell alone in open water, at a power no shipped genome can command. Below 192 `Q10`
  of thrust a cell is pushed backwards by the wake it makes, `drifter.mm` produces 158, and in a
  crowd the first cilium returns 3% of its open-water speed. Motility is not a cheap thing nothing
  needs; it is a thing the engine does not currently do.
* **Not blindness.** `hunting_probe` established that a photosensor reading the metabolic band
  steers a cell to a crowd five squares away, and that swimming blind does not. Homing works.

---

## 5. Light is not scarce anywhere in the library

Chloroplast rate is `throughput_per_param × param × light`, so intensity multiplies income
directly. Sixteen `ancestor` founders, mutation off, at four horizons:

```text
 intensity      12k       25k       50k      100k    med E
      1024     1049      1062      1059      1058      102
       768      990       994       994       994     2093
       512       83        81       813      1041     2049
       256       48        32        32        32       93
       128        0         0         0         0        0
```

The first reading of this sweep was taken at 12,000 ticks and reported a cliff between 512 and
1024. **There is no cliff there.** A dim slide has a long lag phase and then converges to the same
ceiling: half intensity holds eighty cells until tick 25,000 and a thousand by 100,000. The real
knee is between 256 and 512, and extinction is at 128.

Against that, the library: 1024 in eight scenarios, 1536 in two, 4096 in the two vent slides.
Every one of those is at or above **four times** the intensity at which light starts to bind.

Two scenarios do make light scarce, and neither has a recorded result anywhere:

* `seasons.ron` runs a 240-tick day inside a 96,000-tick year, summer days at 1280 and **winter
  days at 224** — below the extinction knee — with nights at zero.
* `the_long_dusk.ron` declines from 1536 to nothing over a million ticks, so it crosses the knee
  somewhere around tick 830,000.

So the mechanism for scarcity exists in the scenario format and is used twice, but every slide
that anything is *measured* on — `soup.ron` above all, which is the control condition for the
whole tree — is on the flat top of the curve. Light is a free good in every result this project
has, and `light_occlusion`, the one mechanism that would make it rival between cells rather than
merely finite, is off by default and set in exactly one scenario.

The consequence follows in one step. A second trophic level exists in nature because primary
production is limited; where sunlight is unlimited, being a producer is strictly better than
eating one, and no pricing of the weapon changes that.

---

## 6. Turgor is a division-rate tax, and it forbids every slow strategy

`osmotic_upkeep` charges quadratically on solute above four interior capacities. The design intent
(SPEC §17.7, `STIFFNESS.md`) is a hoarding tax — a fixed point in a quantity that otherwise climbs
forever. What it actually is, in the population:

A cell's solute climbs monotonically, and three things independently make it climb.

**The genomes eat unconditionally.** Every shipped `#feed` gene is the same twelve instructions,
copied verbatim: eat 40 carbon dioxide, eat 20 oxidant, eat 16 carbon, drop each result. Not one
genome in the library reads a membrane chemical reading before eating, so none of them can tell a
full cytoplasm from an empty one.

**A legal amount of everything is sixteen times the threshold.** `interior_capacity` bounds one
chemical at a time — 64 units each, sixteen of them — and `osmotic_load` sums all sixteen.
`biology.rs` says so in its own doc comment. A cell obeying every rule the engine enforces holds
sixteen capacities against a threshold of four.

**And the metabolic step ignores the capacity entirely.** Of the five ways matter enters a
cytoplasm, three respect `interior_capacity` — `EAT` through `CellHost::headroom`, lysosome
digestion and filter capture both through an explicit `room` term — and two do not:
`cell_step`'s photosynthesis and respiration arms `saturating_add` straight into the interior with
no check at all (`metabolism.rs:869` and `:916`). That is how the measured load gets past even
sixteen capacities, which one founder below does.

The only thing that ever *removes* solute is division, which halves it. So the charge is quadratic
in **how long a cell has gone without dividing**. Measured over one founder alone for 6,000 ticks,
eight of the sixteen founders are dead by the end, and six of those eight died swollen — 819 to
1,138 units against a threshold of 256:

```text
            genome   cells  births  died at   energy   solute   damage
       ancestor.mm     598    1878    alive      754      455        0
        drifter.mm      47     290     1548        0      911        0
        hoarder.mm       0      51     1503        1      883        0
     oscillator.mm     499    1511     1618        2     1138        0
      scavenger.mm     419    1260     2963        3     1108        0
         sponge.mm     383     929     3999        0      819        0
```

`ancestor.mm`'s founder is in the table alive, for contrast, at 455 units and climbing;
`drifter_blind.mm` is omitted because it is `drifter.mm`'s body exactly and dies at the same tick
with the same load. The two of the eight that died of something else are `ancestor_sloppy.mm` at
tick 262 and `predator.mm` at 2,037, both at damage 23–24 against a membrane tolerance of 24 —
poisoned, not swollen. The first is by design (§10.5); the second is `predator.mm` stabbing
itself and its own daughters.

The `cells` column is the lineage and the `died at` column is the individual, which is why
`ancestor.mm` has 598 descendants alive while its founder is not among them. A lineage that
divides fast enough survives this; the founder does not have to.

`reflex_probe` found this from one direction ("an undivided cell dies of turgor"). This is the
other direction, and it is the one that matters for balance: **any strategy that trades
reproduction rate for anything else is killed by the osmotic charge.** There is no dormancy, no
lean season, no sit-and-wait ambush, no slow-growing sessile, no k-selected life history — not
because those are priced badly, but because not dividing is lethal within fifteen hundred to four
thousand ticks regardless of how rich the cell is. `reflex.mm` is the clearest case: 0 births in
6,000 ticks, 2,107 energy in hand, and 121 units of solute only because it never earned enough to
fill up.

This is a second, independent reason the hunter loses: hunting is time not spent dividing.

### 6a. The correction: it is oxygen, and it is not the genomes' fault

**The three paragraphs above blame the wrong thing, and the measurement that settles it is
`what_a_swollen_cell_is_swollen_with`.** The unconditional `#feed` genes are real and they are
worth fixing on their own account, but they are not what makes a cell swell. This is what a
founder is actually carrying:

```text
ancestor.mm        solute   energy   the three largest holdings
   tick 1000          314     1028   oxygen 210,  sugar  74,  carbon 16
   tick 4000          823     1706   oxygen 582,  sugar 212,  carbon 16
```

**Seventy-one per cent of a swollen cell is oxygen**, and no genome in the library vents it. The
cause is §1's other finding, arriving from the far end: every shipped genome carries a `param 60`
chloroplast against a `param 50` mitochondrion, so it fixes 3,840 `Q10` a tick and can burn 3,200.
Photosynthesis makes one oxidant for every substrate and respiration consumes one of each, so
**both** accrue, at 640 a tick, forever — and `cell_step`'s photosynthesis arm writes them in with
no capacity check, where `EAT` respects one. A cell cannot eat its way to that; only its own
chloroplast can put it there.

The corroboration is `reflex.mm`, the one genome that vents chemical 14, and the one genome in the
library that does not swell: 38 units against everyone else's 800 to 1,150.

### 6b. What happened when it was fixed, which is why it is not fixed

Recorded because the next person will have the same idea, and because the outcome is a finding
rather than a failure.

Three changes were tried and measured, in this order:

1. **Teaching every `#feed` gene to read before eating** — the immediate becomes a level to hold
   rather than a helping to take, `EAT` taking the shortfall. It works exactly as designed and it
   is aimed at the wrong thing: solute barely moved, and the ancestor went from 1,878 births in
   six thousand ticks to 24, because 16 was never a sensible *level* of structural carbon.
2. **Venting the oxidant** — the excess above a level, `EMIT`'s mirror of the same idiom. This
   works: every genome's solute fell from 800–1,150 to 108–222, every founder in the library
   survived six thousand ticks, and `marble.mm` went from 1 descendant to 262 and `parasite.mm`
   from 4 to 1,209. But it also costs a quarter of the growth rate, because what is being vented
   is carbon the cell spent light to fix.
3. **Matching the chloroplast to the mitochondrion** — the elegant version, since a chloroplast
   larger than the engine it feeds buys no energy at all. It removes the surplus at the source,
   fixes the solute without the vent (the ancestor holds 91 units, flat), and passes the frame
   budget.

And **3 still breaks two acceptance tests**: `sentinel.mm` stops reproducing, and
`ancestor_sloppy.mm` — the deliberately broken control — now dies inside the 300 ticks
`every_shipped_genome_fits_the_nucleus_it_builds_for_itself` allows it. Both were confirmed
against the committed library, so both are consequences of the change and not pre-existing.

**So the library is unchanged and the diagnosis stands.** The organelle sizes in `genomes/` are
not independent numbers: each was chosen against the others, and the nucleus sizes, the membrane
targets and the divide gates were all calibrated on a cell that hoards. Re-sizing one organelle
across fourteen genomes is a re-tune of the whole library, and CLAUDE.md is explicit that a
failing acceptance test is a finding to report rather than a number to move.

What it wants is the panel, not judgement: `mm-cli balance` measures sixteen founders a side over
three seeds across five worlds, which is the instrument for "did this make the library better",
and the founder probe — one founder, one seed — is not. That probe's own header now says so, after
`ancestor.mm` and `mutator.mm`, which have identical `#divide` genes and differ only in length,
came back at 4 cells and 622.



It is worth being precise about the fault, because turgor is a good mechanism badly aimed. The
charge should be on *holding* solute, and it is; the problem is that nothing but division ever
reduces the holding, and the shipped genomes acquire solute on a timer. Both halves are fixable
and neither is the quadratic.

---

## 7. What the sensors can and cannot see

Two questions came up directly and they have short answers.

**The EM profile is real and it is thin.** `OrganelleType::EM_BANDS` is two bands, accumulated
from energy actually paid as it is paid, cleared every tick, and read by a photosensor at
`OGET` indices 3–8 (magnitude and both gradient components per band) out to `ecology.em_range` =
6 squares, falling off as inverse square. It is honest by construction — a cell cannot lie about
what it spent. It is not colour; colour is `ChemicalDef::colour` and is drawn, never sensed.

But **only two things in the whole engine emit**:

| band | emitter | |
| --- | --- | --- |
| 0, mechanical | spike upkeep actually paid (`ecology.rs:433`) | an extended spike, and nothing else |
| 1, metabolic | total upkeep actually paid (`metabolism.rs:1082`) | body size, turgor and leak |

So a swimming cell is silent, a gripping holdfast is silent, a filter is silent, and a dividing
cell is silent. The signature reports "how big and how taxed", plus "is it armed". That is enough
for the hunter `hunting_probe` demonstrates — the loudest thing on the slide is a large well-fed
autotroph, which is exactly the right prey — and it is not enough for anything subtler.

**The signature is a homing sense, not a searching one.** `hunting_probe` measured it: at 20
squares the steered swimmer reads a gradient of zero and sits perfectly still. Six squares is
the whole horizon.

**A bloodhound needs no new sense — it needs something to smell.** This is worth stating
carefully, because "damage is private" makes the gap sound like a sensing problem and it is not.
The sensing half is already built and free: a chemosensor reports a concentration and both
components of its gradient, and a genome that climbs one is four instructions. What is missing is
that **nothing leaks when a cell is hurt**. `cells.damage[i]` moves and no chemical moves with it,
so there is no plume to climb.

That is what `FEEDING.md` §8 ranks first, and the shape of it matters: a wounded cell leaks a
fraction of its *interior* into its square in proportion to `damage`. No new organelle, no new
opcode, no new sensor, no new accounting — the substrate already conserves and diffuses, and the
chemosensor already reads it. The bloodhound is then an existing sense pointed at a signal that
now exists.

What is available today is a *metabolic*-glow bloodhound — climb the band-1 gradient — which finds
the fattest cell rather than the weakest one. That is a different animal and a good one, and
`stalker.mm` is it. §10 argues the two are complements rather than substitutes.

**And nothing draws any of it.** `grep emission crates/mm-app` returns nothing. The microscope
cannot show what the cells can smell, which is a product gap as much as a simulation one — the
species wiki has no way to say "this one is loud".

---

## 8. The strategies the mechanics should support, and what each is missing

Taking the catalogue and the physics as they stand, here is every living the engine can express,
what it would take to see one, and whether it is reachable today. This is the list the rebalance
should be measured against.

| strategy | mechanism it would use | state |
| --- | --- | --- |
| **Sit-still autotroph** | chloroplast + mitochondrion | ✅ works, and wins everything |
| **Osmotroph** | `EAT` on a dissolved substrate | ✅ works, but only `the_long_dusk` seeds free sugar |
| **Hoarder / diel battery** | vacuole + held sugar, burnt at night | ⚠️ mechanism complete, loses under uniform light as designed; **never tested under a real night**, which is the only condition it was built for |
| **Sessile filter feeder** | holdfast + barrier + detritus + slip | ⚠️ **works, and earns nothing** — see §8a |
| **Ram feeder** | cilia + `captured`'s relative-speed term | ❌ expressible, no genome does it, and no scenario has detritus and open water together |
| **Ciliary suspension feeder** | cilia stirring their own square + holdfast + filter | ❌ FEEDING.md §7 flags this as one probe that has never been run: cilia already inject impulse and `slip` is already computed, so an anchored ciliate may already filter on its own current |
| **Scavenger** | lysosome on carrion | ⚠️ works, pays nothing extra (mitochondrion cap), best-performing non-ancestor loadout purely because a lysosome is cheap |
| **Ambush predator** | spike, retracted until contact | ❌ `sentinel.mm` is this and **has never drawn** (§4a); its 24% share is upkeep, not hunting |
| **Pursuit predator** | photosensor + cilia + spike + lysosome | ❌ `stalker.mm`, 1.5% share, and it has never drawn either. All four faults of §4 apply, plus §4a |
| **Bloodhound** | gradient of injury | ❌ **damage is private**; not expressible at all |
| **Pack hunter / histophage** | arrive together at a wound | ❌ same |
| **Parasite** | `JOIN` + `INJECT` into a host nucleus | ❌ mechanism complete and **never once observed**; `reflex_probe` found `parasite.mm` branches on a junction-port reading that does not exist, so its `connected` state is unreachable and it has never injected anything |
| **Toxicyst / chemical warfare** | concentrate peroxide, `EMIT` on a neighbour | ❌ legal today with existing instructions, never measured |
| **Cross-feeder** | pathway A's waste is pathway B's substrate | ❌ built at M10.3, **no scenario authors a pathway set**, so it has never run |
| **Anaerobe** | low-yield pathway that wins where oxidant is scarce | ❌ `Pathway` has no oxidant ratio; FEEDING.md §8 item 2 |
| **Colony / tissue** | junctions + differentiated expression | ⚠️ `reflex.mm` builds one; it does not divide at all (0 births in 6,000 ticks) |
| **Piercing-sucker** | take through a junction | ❌ `JXFER` is push-only by design |
| **Dormancy specialist** | `HALT`, wait out a bad season | ❌ **forbidden by turgor** (§6), which is the finding this document adds |

Twelve of nineteen are unreachable or unexercised, and the reasons cluster into three: the
mitochondrion cap, the absence of scarcity, and the division-rate tax.

### 8a. The filter feeder, measured properly, and the third confirmation of §1

`sponge.mm` on `the_drift.ron` seeded the ordinary way ends at 59 cells against `ancestor.mm`'s
60, which says nothing: `place_founders` spreads founders over the whole slide and a holdfast
grips nothing unless the body overlaps a barrier, so most of those sponges never anchored and
never had any water going past them to strain.

Seeding both lineages **along the wall** — the upper barrier of that scenario, at y = 31 — is the
fair test, and it has now been run. 30,000 ticks:

```text
        genome   cells     med E   filtered   detritus left in the water
     sponge.mm      59       409     55,277                      717,097
   ancestor.mm      66       465          0                      717,111
    hoarder.mm      58       388          0                      717,111
```

**The mechanism works.** The sponge anchored, refused the drift, read a real slip, and pulled
55,277 units of detritus out of the water over the run — every part of `captured`'s rate law
doing what SPEC §17.4 designed it to do.

**And it lost anyway**, to a cell standing next to it doing nothing but photosynthesise.

The last column is why, and it is §1 again in a third costume. The filter delivers **structural
carbon**, at about 0.023 units per cell per tick after `capture_efficiency` — against a growth
rate of 0.25 units a tick, and into a world with **717,000 units of detritus still floating in
it**. It is a working pipeline delivering a resource nothing is short of. The holdfast's 221
`Q10` a tick of upkeep is charged all the same.

So all three of the engine's alternatives to photosynthesis — predation, scavenging and
filtering — fail for one reason in two forms: what they deliver is either capped by the
mitochondrion (energy substrates) or not scarce (structural matter). Neither is a pricing
problem.

---

## 9. Which dial actually moves the answer

One parameter changed at a time — never two — because the value of this is knowing which lever
matters, not producing a world where the hunter happens to win. Sixteen founders a side,
`stalker.mm` against `ancestor.mm`, 80,000 ticks, mutation off.

```text
                   variant   stalker  ancestor    sponge  ancestor
                as shipped        16      1045       333       440
                turgor off        48       996       210       437
  spike 8x cheaper to hold        16      1045       333       440
    a corpse loses nothing        25      1071       345       416
            light is rival       140      1560       244       319
                half light       356      1129       324       573
    half light, turgor off       410      1115       320       559
```

Read the `stalker` column as a share of its own match: 1.5% as shipped, 4.6% with turgor off,
**8% with light rival, 24% at half light, 27% with both**.

**Pricing the weapon changes nothing.** The `spike 8x cheaper` row is bit-identical to the
control — not close, identical, over eighty thousand ticks. §4a says why.

**Fixing the yield of the kill changes nothing.** Making a corpse lossless — `carrion_fraction`
1, `digestion_efficiency` 1, `digestion_rate` 8× — moves the hunter from 16 cells to 25 and moves
the prey *up*. This is `FEEDING.md` §4's finding reproduced from the other end: supply was never
the limit.

**Scarcity is the only thing that moves it, by a factor of sixteen.** Halving the light takes the
hunter from 1.5% of the slide to 24% of it, and it does so without shrinking the world — the
totals are 1,061 as shipped and 1,485 at half light. That is the shape a rebalance wants: not a
smaller world, a world where being a producer is no longer free.

Note the `light is rival` row raises the *ancestor* too, from 1,045 to 1,560. That is
`rigidity_gain` at 16384 changing how cells pack, not occlusion feeding them; it is a reminder
that `the_thicket.ron`'s four settings are one setting and should not be taken apart.

The `sponge` columns are a control on the whole exercise: a holdfast with no barrier to grip and
no detritus to strain is pure upkeep, so its share should move only with the general cost of
living, and it does — 43% as shipped, 32% with turgor off, 36% at half light. Nothing in the
predation dials touches it.

---

## 9a. Do organelles cost too much? No — and that is the worse answer

The obvious reading of §1 is that the catalogue is priced too dear, and it is the first thing
anybody says on seeing that a `param 80` spike at full extension costs 1,482 `Q10` a tick against
a gross income of 2,400. It is worth testing rather than assuming, because if it were true the fix
would be a column of numbers.

It is not true. Every `upkeep` and `upkeep_per_param` in the catalogue, scaled together, sixteen
founders on the soup with **mutation on** — the one question in this document that needs it —
forty thousand ticks:

```text
  upkeep   cells    organs  loadouts   types carried by 1% or more of the population
     25%    1023      4.00         1   membrane, nucleus, mitochondrion, chloroplast
     50%    1041      4.00         2   the same four
    100%    1031      4.00         3   the same four
    200%     997      3.98         4   the same four
```

**Four times cheaper buys nothing.** The mean organelle count does not move off 4.00 — the loadout
the founders were seeded with — across an eightfold range of price, and no fifth type reaches one
per cent of the population at any of them.

The reason is §1 read the other way round. A price suppresses a thing that would otherwise pay;
these do not otherwise pay. **No organelle but the mitochondrion appears in the income
expression**, so a free chemosensor earns nothing, a free cilium earns nothing on a uniform slide,
and a free spike earns nothing because the mitochondrion cap binds before the food does. Zero cost
against zero benefit is zero, and there is no gradient for evolution to climb at any price.

That is the more useful answer, because it rules out the cheap fix. Repricing the catalogue is a
morning's work and would have produced exactly the table above with the population column jittering.

**One entry is genuinely mispriced, and it is the exception that shows the rule.** §11 is the
vacuole, whose upkeep is charged on the container while its saving is only on the contents — the
one organelle whose function *is* in the economy, and the one where the price does decide the
outcome.

---

## 10. The recommendation

Ranked by how much of §1–§6 each item repairs, against what it costs to build. Items 1 and 2 are
the ones that matter; everything below them is refinement.

**1. Make light scarce, and make it rival.** §9 says this is the only dial that moves the answer,
by a factor of sixteen, and §5 says why the question has never come up: every slide anything is
measured on is on the flat top of the light curve. Two changes, independent of each other:

  * **Bring the default scenario intensity down from 1024 towards 512.** The population ceiling is
    barely touched — 994 against 1058 at 100,000 ticks — and the *surplus* is not, which is exactly
    the shape wanted: the same world, with less slack in it. At half light `stalker.mm` goes from
    1.5% of a slide to 24% of it without anything else changing. Note the lag: a dim slide takes
    tens of thousands of ticks to leave its lag phase, so every acceptance horizon has to be
    re-checked, not just every acceptance number.
  * **Turn `light_occlusion` on by default.** It is built, measured (`the_thicket.ron`), and off
    everywhere. Finite light bounds the population; *rival* light makes producers compete with one
    another, which is a different and necessary thing. Take `the_thicket.ron`'s four settings
    together — §9's `light is rival` row shows they move the population as a unit and should not be
    separated.

### Why dimming the light is not merely a nerf

The obvious objection to item 1 is that making the world poorer is a blunt instrument: everything
gets less, nothing changes shape. It is worth writing down why that is wrong here, because the
mechanism it relies on **already exists and is lossless**, and it is the reason to do this before
anything else.

A dark that a cell has to survive forces it to *store*. Energy will not do — `energy_reserve`
leaks anything above two thousand units, and `apply_deaths` dissipates whatever is left as heat
the moment a cell dies, on the explicit ground that "a corpse is not a battery". So the only way
to carry a night is to store **matter**: fix sugar while the sun is up, hold it out of solution in
a vacuole so turgor does not charge for it, and burn it in the dark. That is exactly what
`hoarder.mm` is, and its own header says it should lose under uniform light and that if it does
not, the vacuole is too cheap.

And then the second half. `apply_deaths` returns a dead cell's **whole cytoplasm to the square it
died on** (`biology.rs:1695`) — every chemical it was holding, in full, before any of the
predation arithmetic of §4 applies:

| route | yield of a cell holding 200 units of sugar |
| --- | --- |
| the corpse | mass × ½ × ⅔, digested by a lysosome, on the victim's square |
| **the cytoplasm** | **200 units of sugar, whole, taken by `EAT`, which is free and instant** |

Sixty-four units of sugar — one interior capacity, all a killer can hold at once — is 49,152 `Q10`
of energy once burnt, against a division at about 24,000. **One fat prey is two daughters.** No
lysosome, no `carrion_fraction`, no `digestion_efficiency`, none of the three lossy steps that
make a corpse worthless. It still has to go through the mitochondrion, so it is drunk over twenty
ticks rather than swallowed in one, and the killer has to be standing there before it diffuses.

So the chain is: **dark forces storage, storage is matter, and matter is exactly what a dying cell
hands to whoever is standing on it.** Dimming the light does not merely make producers poorer, it
makes them *worth eating*, through a channel that is already built, already conserved, and already
free of every loss that makes predation not pay today. That is why item 1 comes before item 2 and
not after it — and it is a prediction the panel in `mm_core::balance` is pointed directly at, since
`seasons` and `dusk` are the two worlds in it that make the dark real.

It also predicts what should be watched for and would be a finding either way: if `hoarder` still
loses in `seasons`, the vacuole is too dear or the night is too short; and if `hoarder` wins there
but `predator` does not follow it up, the missing piece is the killer's ability to *find* a fat
cell, which is the metabolic glow of §7 and the one sense that already works.

**2. Then make an acquisition route deliver something respiration cannot.** This is the fault of
§1, and it has to be fixed at the mechanism rather than the price list — no reprice of the
catalogue can help, because no entry in it but the mitochondrion is in the income expression. Two
candidates, both already ranked first and fourth in `FEEDING.md` §8:

  * **Blood in the water** — a wounded cell leaks a fraction of its interior in proportion to
    `damage`. No new organelle, no new opcode, no new accounting: the chemosensor already reads
    gradients and the substrate already conserves. It simultaneously creates the bloodhound, makes
    pack attack expressible, and moves predation's yield towards the predator.
  * **Lysis on the spike's free `control[1]`** — flesh into particulate in one step rather than
    three with two lossy conversions, applying to the living, depositing where the *predator*
    stands. That last clause is the largest term in §4's arithmetic.

  **Second, not first, and §8a is why.** `FEEDING.md` recommends both partly because they deliver
  *structural matter*, which bypasses the mitochondrion cap. §8a shows bypassing the cap is not
  sufficient: the filter already delivers structural matter, and loses, because structural matter
  is not scarce either. These are still the right two items — the spatial term in §4 is the largest
  one and only lysis fixes it — but they buy nothing until item 1 or item 4 makes something scarce.

**3. Give turgor a way out other than dividing.** §6 is what forbids every patient strategy, and
there are three fixes, of which the third is the honest one:

  * The shipped genomes should read before they eat. Every `#feed` gene should gate on a membrane
    chemical reading. This is a genome fix, not an engine fix, and it should happen regardless.
  * The vacuole should be worth building. `hoarder.mm` sequesters 200 units for 216 `Q10` a tick
    and still dies of turgor at tick 1,503.
  * **Passive transport.** A cell that cannot excrete down a gradient has no way to shed solute
    except by splitting. `organelle.rs:547` records why membrane permeability is unimplemented and
    the reason is a good one — `Organelle::finished` starts every control wide open — but the
    consequence is this. Permeability and the pump are one design, and the pump is the one
    catalogue entry that is priced, buildable, and read by nothing.

**4. Make the carrying capacity economic rather than spatial.** §3 says the slide is a packing
contest with 92% of its matter unused. Either the structural monomer should be scarce enough to
bind — `the_thicket.ron` already seeds 40 a square rather than 400, on `CHEMISTRY.md` §6's measured
knee — or `soup.ron` should stop being the control condition everything is measured on. The
cheapest version of this is to reseed the default slide near the knee and re-take the acceptance
numbers.

**5. Fix the genomes that do not work.** Separately from the balance, and cheaply. Four of them
are broken in a way that makes the library misleading about its own engine:

  * **`sentinel.mm` and `stalker.mm` have never wounded anything** (§4a) — their kin check reads
    an unbadged cell as an empty square. This is the one to fix first, because both genomes are
    shipped as demonstrations of a mechanism they do not exercise.
  * **`parasite.mm` has never injected anything**, because it branches on a junction-port `OGET`
    reading that does not exist: the port falls through `CellHost::oget`'s sensor arm,
    `read_sensor` returns `None` for it, and the genome is handed a zero forever.
  * **`reflex.mm` never divides at all** — 0 births in 6,000 ticks.
  * `marble.mm` gets 53 births and ends at one cell.

Three of the four are a genome reading a sensor that cannot tell it what it needs, which is worth
noticing as a pattern rather than four bugs.

`ancestor_sloppy.mm` is **not** on that list, and it is worth saying why since the probe reports
it dying at tick 262. It differs from `ancestor.mm` by one immediate — it emits chemical 15
instead of 13, which is one bit — so it never excretes its peroxide and poisons itself. That is
the genome working exactly as designed, and 262 ticks is now the measured price of failing to
excrete.

**6. Draw the signature.** Nothing in `mm-app` reads `cells.emission`. The microscope should show
what the hunters can smell, and the wiki should be able to say that a species is loud.

**7. Measure the three that were never measured.** Each is one probe and each could cancel work
above it: whether an anchored ciliate already filter-feeds on its own current (FEEDING.md §7),
whether a toxicyst pays, and whether the hoarder's battery wins under a night long enough to need
it. `the_long_dusk.ron` exists and no result from it is recorded anywhere.

---

## 10a. What the panel says to do first

The four gates, on the library as it stands (with §4a's badge fix landed and nothing else):

```text
  viability      pass   extinct everywhere: []
  payoff         FAIL   pays nowhere (floor 400): ["hunter", "marble", "predator"]
  discrimination pass   median spread 536 (floor 100), distinct winners 3
  no sweep       pass   swept the panel: []
```

Three of four pass. That is a better starting point than §2 suggested and it narrows the work
sharply.

**The one failure is predation.** `hunter` reaches 8 of 1000 at its best and `predator` 263, and
neither clears the floor in any of five worlds — including the two built to make light scarce. So
§4's account survives contact with a wider panel: the weapon is not the problem (§9), the yield of
the kill is not the problem (§9), and now *scarcity on its own* is not the problem either. What is
left is the two mechanism items — **blood in the water and lysis** — and the panel has now removed
the objection §10.2 raised against doing them first. They were held back until something was
scarce; `dusk` and `seasons` make light scarce and predation still pays nowhere.

**The storage prediction failed, and that is the finding §10 asked for.** `hoarder.mm` is extinct
in `seasons` and in `dusk` — the two worlds its own header says it exists for. §10's dark →
storage → feast chain predicted this would be where the vacuole finally earned itself, and it does
not. Its own text says which way to read that: *"if `hoarder` still loses in `seasons`, the vacuole
is too dear or the night is too short."* On the numbers, both look implicated — `seasons` at winter
224 is below the extinction knee of §5, so it is not a lean season, it is a cull, and almost
nothing survives it (nine of eleven contenders extinct). **The panel entry wants re-cutting before
it can answer the question**: a winter that thins a population rather than ending it, which is
somewhere between 256 and 512.

**`marble` failing the payoff gate is a different thing** and probably not a balance fault: it is a
`param 255` membrane, which is 71 units of structural carbon, and `the_thicket` — where it does
best, at 340 — is the only world in the panel that makes carbon scarce. It is a genome that needs
a world nobody has written yet.

So the order the panel argues for, replacing §10's:

1. **Re-cut `seasons` so its winter thins rather than culls**, and re-run. One number in
   `shipped_panel`, and until it is right the panel cannot answer the storage question at all.
2. **Then blood in the water, and lysis.** The objection to doing them first is gone.
3. **Leave the light default alone.** §10.1 wanted the default dimmed; the panel says the library
   already contains dim worlds and that they discriminate. What was missing was measuring on them,
   not making the control condition darker.

## 11. The hoarder, and the falsification of §10's central chain

§10 argues that dimming the light is worth doing before anything else, because dark forces storage,
storage is matter, and matter is what a dying cell hands to whoever is standing on it. The prey
half of that is measured and holds — a cell holding 200 units of sugar is worth 240% of a division
to its killer, by `EAT` alone. The chain still fails, at the first link, and this is the account.

### 11.1 The hoarder could not live anywhere

`hoarder.mm` was extinct in every world in the panel, and the panel column was read as "the winter
culls" (§10a). It is not the winter. It **starves**, and never once poisons itself — in `seasons`
by tick 500 and on the control slide by tick 2,500. The world it was written for merely hastens a
death that was already happening in the soup.

```text
holds 837 units of free solute, threshold 256
  excess 581  ->  ratio 9,296  ->  turgor 2,632 Q10 a tick
  gross income                                2,400 Q10 a tick
```

The tax on what it was storing exceeded everything it earned, before a single organelle was paid
for. Setting the two equal locates the cliff exactly: **this engine can hold about 810 units before
storage costs it everything**, and the hoarder sat at 837 — over the edge by three per cent, which
is why it died on every slide rather than only the dark ones.

### 11.2 A vacuole exempts `param` units, and `param` is a `u8`

So one granule can hide at most 255 and this cell needs 510. The strategy was never mispriced; it
was **out of reach in one organelle**, and no amount of tuning a single number could have found it.
Measured on the soup:

```text
   granules   cells   exempt   free solute
          1       0        -             -
          2     591      510           656
          3      33      765           393
```

Two, not three: the third granule is cheaper turgor and a worse cell. Each costs 36 units of
structural carbon to build and 271 `Q10` a tick to carry whether or not there is anything in it.
`hoarder.mm` now builds two.

### 11.3 And storing against the dark still does not pay

The two-granule hoarder against the reference, across the panel:

```text
     world    share
      soup       71
   thicket      145
      dusk        0*   the light runs out for good
   seasons        0*   the light comes and goes
     drift      372
                       * extinct at every seed
```

**It is extinct in exactly the two worlds it exists for, and does best where storage is
irrelevant.** The arithmetic is the same shape as §11.1 and the term is different:

```text
seasons, mean light about 376 of 1024
  photosynthesis 3,200 x 376/1024 = 1,175 Q10 a tick of substrate
  respiration recovers 0.75 x     =   881 Q10 a tick of energy

  ancestor upkeep             460  ->  net  +421   lives
  hoarder  upkeep 460 + 542  1,002  ->  net  -121   dies
```

The two granules alone flip it from solvent to insolvent. **Upkeep is charged on the container and
the saving is only on the contents**, so a storage organelle costs the same empty as full — and in
the dark, where income falls, the fixed cost is what becomes unaffordable. A storage organelle that
costs more per tick than the storage saves is not a storage organelle.

### 11.4 What this does to §10

The prey half of the chain is intact and the predator half never gets to start, because **nothing
can afford to get fat in the dark**. So the cost side has to be fixed before the scarcity side does
anything, which reverses §10.1 and §10.2 for the second time.

The specific change this argues for is narrow rather than a reprice of the catalogue — §9a rules
that out — and it is a *shape* change rather than a number: the vacuole should be charged for what
it holds rather than for how large it is, or its upkeep should be small enough that an empty one is
free. Every other organelle in the catalogue does something every tick it is carried. A vacuole
does something only when there is something in it, and it is priced as though it did not.

---

## 12. Why nothing specialises, which is three different problems

The loadout every evolved cell converges on is **four organelles** — membrane, nucleus,
mitochondrion, chloroplast — and §9a establishes that price is not what holds it there. The design
intuition it is failing against is a shape rather than a number: sixteen slots is the hard cap, a
soft cap somewhere near twelve past which a body should have to be delivering something
extraordinary, and a specialist putting four or six or eight of its slots into the one thing its
niche rewards. Against that, **four of the same organelle is currently an extreme outlier**.

The catalogue splits three ways under that question, and the three want different work.

### 12.1 The two that already earn cannot be stacked, and it is not economics

`capacity_by_pathway` *sums* over every organelle of a type, so four chloroplasts fix four times as
much and four mitochondria burn four times as much. A matched specialist should earn near four
times an ancestor's income for well under four times its upkeep, because the metabolic floor and
the membrane and the nucleus are paid once either way. It is the one place in the engine where
carrying more of something is supposed to be worth more.

Measured — matched pairs, built by hand so mutation never has to find them, alone on the soup for
twelve thousand ticks:

```text
 pairs  organelles   population   starved   poisoned
     1           4          818     2,177          0
     2           6          666       737          0
     3           8            0        16        153
     4          10            0         0         32
     7          14            0         0         16
```

**They build them.** Eight, ten and fourteen organelles are all constructed successfully, so
neither the slot count, the build cost nor `max_mass` is the wall. And they die of **poison**, not
of starvation — the counters are unambiguous and the default chemical table has exactly one toxic
species.

It is peroxide. `reactive_fraction` is a fixed share of respiratory throughput, so three
mitochondria make three times the exhaust, while excretion is one `EMIT` per pass of the genome.
And it is a double squeeze, because the second half is easy to miss: **adding organelles lengthens
the genome, which lengthens the cycle, so `#grow` runs less often exactly as it needs to run more.**
The cell drowns in its own waste somewhere between two pairs and three.

Nothing had ever tried to carry three mitochondria, so nothing had ever met this. It is the
cheapest of the three problems and the most surprising: the only organelles in the engine that
genuinely pay were capped by their own exhaust rather than by their price or their yield.

#### Fixed, on the organelle the code had already named

`metabolism.rs` carried a note where the mechanism should have been — *"a cell does not decompose
its own peroxide … catalase is a lysosome, an M8 organelle this cell does not have"* — which named
the organelle and did nothing about it. A lysosome now decomposes the cell's own reactive
byproduct into inert waste, at its existing capacity, through the ledger like every other species
change. Measured, alone on the soup, `+cat` being the same body with one lysosome added:

```text
     pairs  organelles   alone   poisoned   share
         3           8       0        153       0
         4          10       0         32       0
     3+cat           9     557          0     294
     4+cat          11     502          0     230
     6+cat          15     433          0     221
     7+cat          16       0         65       0
```

Extinct becomes alive at three, four and six pairs, and poisoning goes to zero. Three properties
are why this is a mechanism rather than a knob.

**Stacking is now a coupled investment.** More mitochondria demand more catalase; both cost slots
and upkeep. The gate in `tests/balance.rs` *still failed* after this landed, until its specialist
was given a lysosome — which is the coupling working rather than a bug.

**It gives the lysosome something to earn**, where before it paid off only where carrion happened
to be lying. That puts one of §12.2's group into §12.1's, which is the shape the whole rebalance
wants.

**Senescence is untouched.** `background_damage` ages every cell whatever it is doing and no
lysosome touches it; what a catalase removes is the *extra* ageing a cell brings on itself by
respiring hard, which is what an antioxidant is for. It is kept out of the water for the reason
the note it replaces gives: free interior decay made *retaining* peroxide an advantage, because it
decayed into carbon dioxide right where photosynthesis needed it.

**The wall moves rather than disappearing, and where it moves to is the finding.** Depth seven
asks for seventeen slots against sixteen, builds sixteen and dies poisoned — so the *slot cap* is
the ceiling now, which is where the design's soft cap was always meant to sit. And the share falls
with depth all the way: 365, 350, 294, 230, 221. **A specialist survives and still loses, and
loses more the deeper it goes.** That is not upkeep — six pairs cost about 1,480 `Q10` a tick
against roughly 14,400 of income, a tenth of it. §0's first open question is what that leaves, and
it is unmeasured.

### 12.2 The ones that could earn and do not

Spike, lysosome, holdfast. Each delivers something, and what it delivers is either capped by the
mitochondrion (§4: food it cannot burn is not food) or not scarce (§8a: the filter works perfectly
and loses, because structural matter is lying about unused). This is the largest group and it is
where §10.2's lysis and blood in the water land.

### 12.3 The ones that can never earn directly, and are not broken

Chemosensor, photosensor, touch sensor, oscillator. These are *information*, and information pays
only where the world varies — no pricing of a chemosensor can make it earn on a slide with no
gradient in it.

They are not the problem they look like. §2a measured `drifter.mm` at **19‰ in the still soup and
927‰ in the drift**: the same body, the same cilia, the same sensor, and the difference is entirely
that one world has somewhere better to be. These organelles work. They have been measured on
`soup.ron`, which is the one world in the library where nothing they report is worth knowing.

**The last two sentences are withdrawn; see §14.4.** The 927‰ is not a swimmer in a world worth
swimming in — `drifter.mm`'s cilia point east into an eastward current, and what keeps its
population off the downstream wall is the *westward wake* they make. It has never produced net
forward motion on any slide. The sensors may well be fine and the cilia are not, so the two halves
of this paragraph have to be re-measured apart from one another.

### 12.4 What that means for the order of work

The three groups want, in order of cost:

1. **Let the earning pair stack.** Faster excretion, a lower `reactive_fraction`, or a peroxide
   sink that is not one `EMIT` a cycle. Any of them unblocks the only specialisation the engine
   already rewards, and none of them is a new mechanism.
2. **Measure on worlds that vary.** Already done and already paying: the panel's five worlds move
   the median contender by 536 of 1000 where the soup moves nothing (§2a). This costs no code.
3. **Give the acquisition routes something to deliver.** §10.2, unchanged, and still the largest
   piece of work.

`SPECIALIST_DEPTH` in `mm_core::balance` is this section written as a gate: a body carrying four of
one organelle must at least be able to live.

---

## 13. What this audit did not settle

* **Whether the sponge would win if carbon were scarce.** §8a shows the filter working into a
  world with 717,000 spare units of detritus. `the_thicket.ron` already seeds structural carbon
  ten times leaner; the same test on a lean slide is one run and has not been done.
* **What the right intensity is.** §9 measures 512 and 1024 and rival light; it does not sweep
  the space, and the interaction between occlusion and intensity is unexamined.
* **Whether any of this survives mutation.** Every number here is mutation-off, deliberately, so
  that a loadout is being measured rather than a population's drift away from it. Whether
  evolution finds the same ordering is a different and longer experiment.
* **The junction economy.** `junctions.transfer_cost` and the whole of SPEC §8 are outside this
  audit; `reflex_probe` covers the parts of it that have been measured.
* **Why a specialist that survives still loses.** §0's first open question, and the largest one
  outstanding. The hypothesis is §3 — a bigger cell takes more area and a share counted in cells
  falls by construction — and it has not been measured. One run comparing the specialist's mass
  and radius against the ancestor's settles it.
* **Whether the active organelles behave like the passive ones.** §9a scaled the *catalogue*, and
  `spike_upkeep`, `THRUST_ENERGY` and `HOLDFAST_ENERGY` sit outside it — the per-tick cost of
  actually using a spike, a cilium or a holdfast was never in that sweep. Everything §9a concludes
  is about organelles that cost the same whether or not they are doing anything. **§14 is the
  cilium's half of this and it turns out not to be a pricing question at all.**

---

## 14. Nothing swims, and the reason is not economic

Prompted by an observation from the microscope rather than from the ledger: on a full slide every
cell sits still and grows from its chloroplasts, and no lineage has ever been watched to move
under its own steam. §4b answered that question once — *"not the cost of swimming… motility is
nearly free, and nearly useless, because on a uniformly lit slide there is nowhere better to
be"* — and that answer is **half right and measured in the wrong place**. It costs what §4b says
it costs. It does not do what §4b assumes it does.

Everything below is `crates/mm-core/tests/motility_probe.rs`:

```
cargo test --release -p mm-core --test motility_probe -- --ignored --nocapture --test-threads=1
```

### 14.1 A cell below 192 `Q10` of thrust is driven backwards by its own wake

One sterile body, alone, still water, 60 ticks, against the same body with the fluid solver
switched off so that the only difference is the water it stirs:

```text
 cilia  param  power   thrust | with wake   no wake     lost  wake Q10
     1     20   1024       80 |      -4.5       4.6     198%      -256
     1     40   1024      160 |      -1.4      11.1     112%      -256
     1     80   1024      320 |      13.2      24.2      46%      -256
     2     80    255      158 |      -1.5      10.9     113%      -230
     2     80   1024      640 |      46.4      49.6       7%      -256
     3     80   1024      960 |      74.4      74.4       0%         0
     4     80   1024     1280 |      99.3      99.3       0%         0
     2    255   1024     2040 |     158.3     158.3       0%         0
```

**A weak swimmer swims backwards.** Not slowly — *backwards*, in the direction opposite the one
its cilia are pointing, at up to 198% of the distance it would have covered in water that did not
push back.

The mechanism is exact, and it is an **asymmetry between two paths into the same cell**:

* **Thrust reaches the cell through its velocity**, which is dragged. `DRAG_RETAIN` is a quarter,
  so a cilium producing `f` settles the cell at `4f/3`.
* **The reaction reaches the cell through the drift**, which is *not*. `step_physics` adds
  `drift` straight to the position step, deliberately and with a comment saying so — a cell
  carried by a current has a velocity of zero. So the wake acts at full strength.
* **And the wake is amplified sixteenfold before it saturates.** `impulse_retain` is 15/16, so a
  cell beating steadily in one square accumulates its own reaction to `16f`, and
  `CurrentField::apply` then clamps the water to `MAX_VELOCITY` = 256 `Q10`. **Any cilium
  producing more than 16 `Q10` saturates the water underneath it**, so the backwash is 256
  whatever the cell is doing.

Set the two equal and the threshold is a number:

```text
    4f/3 = 256   ->   f = 192 Q10 of thrust
```

Below 192 a cell moves backwards; above it, forwards. At full power that is **one cilium above
`param` 48** — and the `lost` column shows the second half, which is that a cell fast enough to
leave the square before the impulse accumulates escapes the wake entirely rather than merely
outweighing it. At three cilia the loss is not small, it is *zero*.

So motility has a **hard threshold with a reversal below it**, and neither is a price.

### 14.2 Every cilium in the library is under that threshold

The shipped genomes, assembled and run as written — one founder, empty slide, 600 ticks:

```text
            genome    cilia     thrust  dx (wake) dx (none)     cells
        drifter.mm        2        158       -8.5      121.5        6
  drifter_blind.mm        2        158       -8.5      121.5        6
        stalker.mm        2         28       -1.4        2.4        2
         reflex.mm        1          0        0.0        0.0        1
       ancestor.mm        0          0        1.4        1.4        8
```

**`drifter.mm` swims backwards.** The genome written to be M3's chemotaxis ancestor — whose header
says *"the cell swims, in whatever direction its cilia happen to be mounted, forever"* — travels
eight and a half squares the wrong way in six hundred ticks, and would have travelled a hundred
and twenty-one the right way in water that did not push back.

Two separate faults put it there, and the second is an ISA-level trap:

**A genome cannot ask for full power in one instruction.** `Template::value` is a `u8`, so `IMM`
pushes at most 255, and a control input is a `Q10` fraction of 1024. `drifter.mm`'s `#swim` gene
is `IMM 255 / ZERO / IMM <slot> / OSET`, which is **a quarter throttle**, and the comment above it
reads "Full power on both cilia". Two cilia at `param` 80 at a quarter throttle make 158 `Q10`,
which is under the 192 of §14.1 by 18%.

Reaching 1024 needs arithmetic, and the idiom is already in the tree: `stalker.mm` writes
`IMM 255 / IMM 2 / SHL` for its spike. It is a genome fix rather than an engine one, and nothing
that drives a cilium does it.

**And `Organelle::finished` starts a new organelle at `control = [1024, 0]`.** So a cilium that no
genome ever touches runs at *four times* the power one that is deliberately switched on does:
`#swim` does not turn drifter's cilia on, it turns them down. That is also why `reflex.mm` reads
thrust 0 — it is the one genome that writes a zero.

`drifter.mm` never writes `control[1]`, the mount angle, so **both its cilia are mounted due
east** and the "one +x and one +y" in its slot comment is not what it builds. `stalker.mm` does
write it — angles 0 and 12, which is the perpendicular pair drifter's comment describes — so this
is drifter's bug rather than a gap in the ISA.

The M3 acceptance test does not catch this. `cilia_actually_move_a_population_around` asserts that
some cell's position differs from the founder's start, and eight squares of backwash satisfies it
as readily as a hundred of swimming.

### 14.3 In a crowd the return on thrust is convex, so the first cilium buys nothing

§4b measured one cell alone in open water. Every cell anybody has *watched* is in a mat. The same
bodies dropped into one end of a saturated ancestor mat — 1,840 cells on a 300×24 channel, so
nothing here reaches the far wall — against the same bodies in open water, 100 ticks each:

```text
rigidity_gain 0  (the default)
 cilia  param  power   open sq |    mat sq  mat path ticks v>0   Q10/t of open
     0      0      0       0.0 |       0.7       9.6         0       0      0%
     1     80   1024      22.0 |       0.8       6.2        38      80      3%
     2     80   1024      77.4 |      27.0      32.2        49     160     34%
     3     80   1024     124.2 |      83.7      96.0        91     240     67%
     4     80   1024     165.9 |     124.0     133.5        93     320     74%
     2     80    255       2.8 |       1.1       5.9         1      38     40%
     2    255   1024     264.4 |     209.0     219.6        96     510     79%
```

**The return on investment rises with the investment: 3%, 34%, 67%, 74%.** That is the wrong shape
for anything evolution has to climb. A lineage can only add one cilium at a time, and the first
one returns three per cent of its open-water speed while costing 80 `Q10` a tick from the first
tick it exists. The regime where swimming works starts at three.

Raced as genomes rather than hand-built bodies — `ancestor.mm` with *n* extra `BUILD`s for a
cilium, against `ancestor.mm`, on the arena slide, 20,000 ticks — the gradient is not merely flat,
it is monotonically downhill:

```text
   cilia   1      2      3      4
   share   33‰    28‰    15‰    17‰
```

So on the control slide there is no path to the working regime at all: every step towards it is
punished, and the reward at the end of the four steps is a world where nothing needed the trip.

**And `rigidity_gain` is zero by default**, which is the second half of this and the one that is
plainly a mistake rather than a trade. `neighbours::firmness` returns 0 unconditionally when the
gain is zero, so the membrane and the turgor a genome pays for in matter and upkeep buy *nothing*
in the contact solver: every cell is maximally limp, `CONTACT_FRICTION` takes three quarters of
its sliding speed every tick, and `REST_SPEED` pins it outright below `Q10/24`. The code's own
comment says exactly what that costs — *"getting into a crowd, through it and out again is
exactly the manoeuvre a soft cell cannot do"* — and then the parameter that would let a cell buy
its way out is set to zero everywhere but `the_marbles.ron` and `the_thicket.ron`. Turning it up:

```text
   two cilia at param 80, full power, in the same mat
   rigidity_gain       0    1024   16384
   of open water     34%     30%     72%
   ticks v>0          49      62     100
```

At the high gain the pinning stops entirely — the cell has some velocity on all hundred ticks
instead of half of them — and a two-cilium body keeps 72% of its open-water speed instead of 34%.
The first cilium is still worth 8%, so firmness lifts the curve without unbending it: the
convexity of §14.3 is the wake of §14.1 and the crowd is on top of it.

### 14.4 And on the one slide where cilia pay, they are working as an anchor

§2a has `drifter.mm` at 19‰ in the still soup and **927‰ in the drift**, which reads as a swimmer
finally earning its keep. It is not. `the_drift.ron` runs a uniform current east at 128 `Q10`;
every cilium in the library is mounted due east, *with* it. Sixteen founders of `drifter.mm` with
one immediate changed — the value `#swim` writes to both cilia — 20,000 ticks:

```text
     power   thrust     wake    cells   mean x    at x>80
         0        0     +128       48       94         48
        64       40      -87      672       69        214
       128       80     -256     1141       53        217
       255      158     -256      964       52        179
      1024      640     -256       28       94         28
```

The channel's downstream wall is at x=90. **At zero power all 48 survivors are piled against it,
and at full power all 28 of them are too** — a cell rowing east in an eastward current arrives
faster and dies there. The population that lives is the one at power 128, sitting at x=53 in
mid-channel, and what holds it there is the **westward wake**, which saturates at −256 and cancels
the +128 current twice over.

So the cilia are not carrying the cell anywhere. They are a holdfast made of backwash, on a slide
with no barrier to grip. The trait §2a credits with the largest swing in the panel is
station-keeping by accident, and the shipped throttle is next to the optimum by luck — 128 beats
255 by 18% and beats both extremes by twenty-four fold.

### 14.5 There is nowhere to swim to anyway, and nothing dies to make room

The slide the observation came from, run headless: `predator_introduction.ron`, sixteen
`ancestor.mm` founders, mutation as shipped.

```text
   tick   cells   births   deaths   refused  contacts moved/cell    thrust    cilia
   1000     510     1528     1034      1154       230      28.90         0        0
   4000    3456     2907     2577     92815      4016      80.73         0        0
   7000    3959      188       87    116344      6551      84.22         0        0
  10000    4135      121       54    119134      7296      85.32         0        0

what the 4135 survivors carry:
   membrane 4135   nucleus 4118   mitochondrion 4124   chloroplast 4126   photosensor 4
```

Three things, and the third is the one that matters most.

* **`thrust` is zero in every interval.** Not one cell in ten thousand ticks beat anything, and
  there is not one cilium in the final population. §9a said no fifth organelle type reaches one
  per cent at any price; this is the same finding with the type named.
* **119,134 divisions are refused per thousand ticks against 121 births.** The slide is 99.9%
  blocked, which is §3's packing ceiling arriving at three times the scale.
* **Deaths fall to 54 per thousand ticks in a population of 4,135** — a turnover of about one per
  cent per thousand ticks, with a mean age of 4,498 at tick 8,000. A saturated slide is not an
  equilibrium with vacancies being competed for. **It is a jam of near-immortal cells**, and a
  world where nothing dies is a world with no selection in it, whatever its mutation rate. That
  is what the microscope is showing: not cells choosing to sit still, but a population that has
  stopped having a history.

### 14.6 What this argues for, in order

The first two are faults rather than balance, and neither is a price.

**1. Stop a cell sitting in its own wake — done, and §14.7 is what it did.** This was the whole
of §14.1 and most of §14.2 and §14.4.

**2. Make the throttle reachable, and fix the genomes.** A genome cannot write 1024 with one
`IMM` and every genome in the library tries to. Two halves:

  * The genome fix is free and should happen regardless: `#swim` should write `IMM 4 / IMM 8 /
    SHL`, and something should write `control[1]` so that a cell with two cilia is not pointing
    both of them the same way. This is §10.5's list with a fifth entry.
  * Whether `Organelle::finished` should default a *cilium* to full power is a real question. It
    is the right default for a chloroplast, and for a cilium it means the first thing a mutation
    builds sets off east at full tilt. Worth deciding deliberately rather than inheriting.

**3. Turn `rigidity_gain` on somewhere that is not one of two scenarios.** It is built, it is
measured, it is in the state hash, and at zero it makes the membrane's contribution to the contact
model unbuyable — the same shape of fault as `light_occlusion` in §10.1. §14.3 measures what it is
worth. The `the_thicket.ron` caution in §9 applies: its settings move as a unit.

**4. Only then ask what a cilium is worth.** Every number in §4b, §9a and §12.3 about motility was
taken on bodies that could not move forward. `drifter.mm` at 19‰ in the soup and 927‰ in the drift
is not a swimmer being judged on the wrong slide, as §12.3 concluded — it is a body whose cilia
have never once produced net forward motion, scoring twice on the merits of its backwash. **That
paragraph is withdrawn and the question is open again.**

### 14.7 What was changed, and what it bought

Two changes, both in `sensing::step_physics`, and neither of them a price. They have to be read
together: either alone removes the reversal and only the pair gives a cilium both of its jobs.

**A cilium's reaction no longer accumulates.** It goes into a new `stir` layer — one entry per
square, rebuilt from the cilia every physics phase and consumed by `refresh_velocity` in the same
tick, so it is scratch on the same terms as `slip` and `crowding` and adds nothing to the state
hash. `impulse` stays what it always was and is now written only by `World::inject_impulse`. The
distinction is that `impulse` is a *disturbance* — something happened and the water is still
moving — while `stir` is a *machine*: cilia are beating here now, and when they stop it stops.

That matters twice. A wake that accumulates to sixteen times one tick's injection saturates at
`MAX_VELOCITY` however small the cilium, so every wake was the same size and none could be
attributed to what made it. And a saturating wake means **one ciliate stirs its square as hard as
a hundred do** — which is precisely the wrong shape for a colony.

**And a cell is not carried by its own wake.** Its drift is moved toward zero by no more than the
thrust it is itself producing, and only against the direction it is thrusting, so it can never
gain from the correction — a cell facing into a current can cancel exactly as much of it as it is
generating and no more, and holding station in a river still costs the full thrust of swimming up
it. The cap is exact because `stir` does not accumulate.

The wake stays **under** the cell, which is the point: `slip` is read at the cell's own square and
`ecology::captured` charges a filter on `slip`, so the same beating that moves a ciliate is the
current it feeds on. Depositing it astern also removes the reversal and was tried first; it buys a
clean swimmer at the price of the pump, and measured, an anchored ciliate's `slip` went to zero.

Measured, one sterile body, still water, 60 ticks — `no wake` being the same body with the fluid
solver switched off:

```text
 cilia  param  power   thrust | with wake   no wake     lost   water under
     1     20   1024       80 |       6.1       6.1       0%          -80
     1     40   1024      160 |      12.4      12.4       0%         -160
     1     80   1024      320 |      24.7      24.7       0%         -256
     2     80    255      158 |      12.1      12.1       0%         -158
     2     80   1024      640 |      49.6      49.6       0%         -256
     3     80   1024      960 |      74.4      74.4       0%         -256
     2    255   1024     2040 |     158.3     158.3       0%         -256
```

**Zero loss at every power, and displacement exactly linear in thrust** — against 198% loss and a
reversal at the bottom of the old table. The last column is the pump still working. The shipped
swimmer settles it: `drifter.mm` goes from **−8.5 squares in 600 ticks to +121.5**, which is
exactly what it does in water it has not stirred.

In a saturated mat the crowd's own tax is unchanged and still convex — 24%, 60%, 69%, 74% of
open-water speed for one to four cilia at the default `rigidity_gain` of zero — so §14.3 stands
and the first cilium is still the weak step. What has changed is that two cilia now cover half a
square a tick *inside a full slide*, where before they covered a fiftieth.

### 14.8 And the genome side, which was two wrong constants

The engine fix leaves `drifter.mm` running its engines at a quarter throttle, because a control
input is a `Q10` fraction of 1024 and `IMM` cannot push more than 255. Both drifters now shift for
it — `ONE / IMM 10 / SHL`, which is `stalker.mm`'s idiom for its spike, and the two files stay
byte-identical in length so the blind control is still a control.

The second constant was not written at all. `Organelle::finished` leaves `control[1]` at zero,
zero is due east, and neither drifter ever set it — so **both cilia pushed the same way** and the
slot comments describing one +x and one +y described a cell the genome did not build. That is not
cosmetic: a cell with one axis cannot steer whatever it reads, so the four instructions M3 has
been waiting for had nowhere to go. `stalker.mm` had it right all along and says why — two
perpendicular mounts make steering two independent scalars rather than an arctangent nobody can
compute in this instruction set.

```text
            genome    cilia     thrust  dx, 600 ticks
        drifter.mm        2        158           -8.5     before §14.7
        drifter.mm        2        158         +121.5     engine fixed
        drifter.mm        2        640         +245.8     and the genome
```

The last row is one cilium's worth of *x*; the other is now pushing north, which is the point.

One thing this deliberately does not touch. `stalker.mm`'s `#hunt` writes the metabolic-glow
gradient straight to `control[0]` rather than a literal, so it is a proportional controller and
its 144 `Q10` on a flat slide is the signal being small rather than a ceiling being hit. Whether
it wants a gain is a separate question from this one, and it is unmeasured.

Still open, and cheap:

* **`rigidity_gain`.** Item 3 above, unchanged.
* **What a cilium is now worth**, which is §14.6 item 4 and is the whole reason for the exercise.
  Every motility number in this document was taken on a body that could not move forward.
* **What a lysosome should cost now that it does two jobs.** It digests carrion and decomposes
  peroxide on one capacity and one upkeep. That is defensible — one machine, two substrates — but
  it was priced when it did one of them.

---

## 15. Two faults in the harness, and what the panel says once they are out

Everything above §14 was measured through `mm_core::balance`, and two of its numbers were not
measuring what they said. Neither is an economic finding; both changed what the economic findings
looked like, so they belong here rather than in a commit message.

### 15.1 The payoff gate was crediting worlds that had killed the contender

`Bout::share` returns `EVEN` — a dead heat — when *both* lineages are extinct at the end, and its
own field documentation says why: "nobody won, and reporting it as a draw at zero would drag a
genome's average down for a world that killed everyone." That is right. What was wrong is that the
500 it returns is a **sentinel for "no result"**, and every statistic downstream read it as a
result.

`Row::best` was a plain maximum over the row. So a contender that died outright in a world scored
500 there, 500 clears `PAYOFF_FLOOR` of 400, and the payoff gate — whose whole question is *"is
there any world in which this machinery is roughly competitive?"* — answered yes on the strength of
a world that had wiped the cell out. The same sentinel reached `spread`, `wins` and
`distinct_winners`, and the per-arena median was taken over dead seeds as well as live ones, which
matters more than it sounds: a median of three seeds is decided by any two of them, so two
wipe-outs and one real bout reported the wipe-out.

Fixed by asking, per arena and per seed, whether the bout was a contest at all — `Bout::contested`,
`Row::contested` — and excluding the ones that were not from every aggregate. On the shipped
library at a quarter-length panel, the gate went from naming one contender to naming six:

```text
                 best, as gated     best where it lived
     hoarder                500                     363
      hunter                500                      20
      marble                500                     288
    predator                500                     195
     stalker                500                     339
     drifter                281                     281   (already failing)
```

Every one of those false passes came from the `seasons` column, which kills the reference too. The
organelle table moved with it, since it reads the same function: **vacuole 500 → 363, cilium
500 → 339, photosensor 500 → 339**, all three of which now read "pays nowhere" and did not before.
`spike` fell 500 → 483 and still clears the floor.

None of this made the library worse. It was already this bad; the gate was not saying so.

### 15.2 `drift` had no better half. It had sixty cells

The fairness control refused the full-length panel outright: `the_drift.ron` mirrored 557 against a
tolerance of 50, at three seeds and again at five. Read as designed, that says the slide has a
better half and every number taken from it is measuring the terrain.

It does not, and this is the more useful of the two faults. **Over twelve seeds the world's median
is 491.** It is not biased in either direction. What it has is scatter — a range of 213 parts in a
thousand — and a median of five consecutive seeds out of that distribution lands up to 82 away from
even. The control fired on variance and reported it as bias, because one number cannot tell them
apart.

Where the variance comes from, measured on the same slide:

```text
  the_drift.ron, two identical lineages, population at tick 12000

    as shipped (current vx=128)          60 cells    share walks: 514 -> 383 over one bout
    same slide, still water            2249 cells    share pinned at 495
    soup.ron, for scale (64x64)        1072 cells    share pinned at 497 from tick 4500
```

The drift world is 96 squares square — **more than twice `soup.ron`'s area and it carries a
eighteenth of the population**, and the current is the whole of the difference. Sixty cells split
between two lineages is thirty each, and thirty is small enough that two *identical* lineages drift
apart neutrally: the share is a random walk, and a random walk's spread grows with the length of
the walk. That is the entire phenomenon. It is not an economy result, it is Wright and Fisher.

Which immediately says what does and does not fix it. More founders does not — the spread is 153 to
319 at every count from 8 to 128, because the population converges to the same sixty whatever it
starts from. Shortening the bout does, because the walk has less time to wander, and the world
converges by about tick 1,500 so nothing is lost:

```text
    ticks    range over 12 seeds    worst median-of-5
    12000                    213               82   <-- refused the panel
     6000                    141               25
     3000                    117               21
```

The `drift` entry is now 3,000 ticks. **Not a widened tolerance** — widening it to admit this world
would blind the control to every real better half by the same amount, and the column would still be
noise, it would merely stop saying so.

A second thing fell out of reading that code and is worth recording separately, because it is not
what fixed the mirror. `Layout::Horizontal` sets each side's lane an eighth of the slide in from its
edge, which on a 96-square slide is y=12 and y=83 — and `the_drift.ron`'s channel runs y=34..61
between walls at y=32..33 and y=62..63. **Both lineages were being seeded outside the channel**, in
open water, with no barrier to grip and none of the detritus, which only enters between y=34 and
y=61. The panel entry promises "a current, particulate food that lags it, and walls to hold on to"
and was placing every contender where none of the three exist — the same correction §8a had already
had to make by hand to get a reading out of `sponge.mm`. Arenas now carry a `lane`, and drift's is
34, the row immediately inside the upper wall, mirroring to 61 inside the lower one.

That does **not** fix the mirror and was measured not to: the population stays at 57 to 66, because
the reference is a photo-autotroph that neither eats detritus nor holds on to anything. What it
buys is the column. On two runs of the same 3,000-tick bout differing only in where the founders
start, **`sponge.mm` goes from 500 to 666 in the drift and `holdfast`'s best in the organelle table
goes with it** — the one shipped genome built to hold on to a wall could not reach a wall, and the
panel had been scoring it on that.

### 15.3 The panel, at full length, with both faults out

Five seeds, every world at its own length, and the fairness control level on all five for the first
time — `drift` at 530 where it was 557 and refusing.

```text
                  soup   thicket      dusk   seasons     drift     best  spread  wins
     drifter        2        89         0         0*      288       288     288     0
     hoarder      196       182         0       n/c-      326       326     326     0
      hunter        0*        0         0*      n/c-        0*        0       0     0
      marble      259       283         0*        0*      341       341     341     0
  oscillator      439       454       468       983       461       983     544     1
    parasite      960       551       618       n/c-      867       960     409     4
    predator       43         0         0*      n/c-      166       166     166     0
   scavenger      410       446       497         0       433       497     497     0
   sentinel       400        76       564       n/c-      522       564     488     2
      sponge      401       412       379       n/c-      666       666     287     1
     stalker        0*        0*        0*      n/c-      288       288     288     0

  viability      pass
  payoff         FAIL   ["drifter", "hoarder", "hunter", "marble", "predator", "stalker"]
  discrimination pass   median spread 326 (floor 100), distinct winners 2
  no sweep       pass
```

Six of eleven pay nowhere — the same six the quarter-length panel names, so the verdict is not an
artefact of bout length. Read the organelle table under it and the shape is one finding rather than
four: **vacuole 341, cilium 288, chemosensor 288, photosensor 288.** Storing, swimming, smelling
and seeing all fail together, and §1 says why they must — none of them appears in the income
expression, so each can only add upkeep. `the_drift.ron`'s own header says the other half of it:

> *"What makes this different from every other scenario is that food goes past. Everywhere else a
> cell's next meal is in the square it is standing in, so position is worth nothing and nothing has
> ever evolved to hold one."*

Food everywhere and always is what makes sensing, swimming, holding station and storing pure cost.
That is a property of the *worlds*, not of the prices, and it is why §9a's result — that scaling the
whole catalogue fourfold changes nothing — is the one to believe over any argument about upkeep.

The last line worth reading off this matrix is the one nothing gates: **the reference is ahead in 44
of the 49 matchups that were a contest.** The only contender winning more than one world is
`parasite`, which is the ancestor plus a touch sensor and a junction port — and whose junction
mechanism has never once fired (§8). The best non-autotroph in the library is the autotroph with a
cheaper body, winning on upkeep rather than by earning anything.

### 15.4 What is still wrong with `drift`, and it is not the harness

Nothing above rescues the world itself. A slide running at **3% of its own still-water capacity**
is one where almost nothing can make a living, filter feeders included, and the panel's most
discriminating column is also its least populated. The obvious question — whether the current is
carrying cells off the slide, or merely stopping them settling long enough to divide — is one probe
and has not been run.


---

## 16. Four worlds, because the prices were never the problem

§15.3 left the organelle table reading vacuole 341, cilium 288, chemosensor 288, photosensor 288 —
storing, swimming, smelling and seeing all paying nowhere and all failing *together*. §9a says why
that cannot be a pricing fault: scaling the whole catalogue from a quarter to double changes the
evolved loadout not at all. Four capabilities fail together because they are worth what the
information or the position they buy is worth, and **every world in the library held still.**

`the_drift.ron`'s own header had already said it, and it is the sentence this section exists to
act on:

> *"What makes this different from every other scenario is that food goes past. Everywhere else a
> cell's next meal is in the square it is standing in, so position is worth nothing and nothing has
> ever evolved to hold one."*

So: four new worlds, each naming one scarcity and the mechanic it should pay for. Two of them
needed no engine work at all — `LightRegime::DayNight` and `LightRegime::Directional` had been in
the code since M1 with **no shipped scenario using either**, and `Directional`'s own doc says it
"is the scenario that phototaxis has a reason to evolve in".

| world | scarcity | for |
| --- | --- | --- |
| `the_lean_water` | structural matter binds before space | anything that earns more per cell |
| `the_short_night` | income stops and starts within a life | the vacuole |
| `the_shallows` | light is a gradient in space | photosensor, cilium |
| `the_tide` | the flow reverses and varies | holdfast against cilium, alternately |

`CurrentField::Tidal` is the one piece of engine work: flow that reverses each half period under a
slower spring/neap envelope, on `LightRegime::Seasonal`'s two-timescale argument that one triangle
cannot modulate another. A spring runs at `MAX_VELOCITY`, past what a cilium at `param 80` can
produce; a neap at an eighth of it is not. **That contrast is the whole design** — if the two
cross, the slide poses nothing.

### 16.1 What the numbers said, including where they said no

All nine worlds pass the fairness control. Three seeds, each world at its own length:

```text
                  soup   thicket      dusk   seasons     drift      lean     night  shallows      tide     best  spread  wins
     drifter        2        95         0         0*      176         0        29         0*        9       176     176     0
     hoarder      213       187         0*      n/c-      326       407         0*        0       112       407     407     0
      hunter        0*        0         0*      n/c-        0*        0*        0*        9         0*        9       9     0
      marble      246       283         0*        0*      341        43       190       236       174       341     341     0
  oscillator      439       452       455       983       461       290       482       460       473       983     693     1
    parasite      958       551       624       n/c-      884       552       752       872       869       958     407     8
    predator       39         0         0*      n/c-      166       144         0*       23         2       166     166     0
   scavenger      410       446       495         0       433       337       432       420       493       495     495     0
    sentinel      403        76       578       n/c-      522       440       197       250       379       578     502     2
      sponge      395       412       379       n/c-      666       646       376       352       671       671     319     3
     stalker        0*        0*        0*      n/c-      280        29         0*        0*        0*      280     280     0

  viability      pass
  payoff         FAIL   ["drifter", "hunter", "marble", "predator", "stalker"]
  discrimination pass   median spread 341, distinct winners 3
  no sweep       pass
```

**`the_lean_water` did what it was built to do.** `hoarder` reaches 407 there — its only score above
the payoff floor anywhere, ever — and the vacuole's best in the organelle table goes 341 → 407.
Payoff failures fall from six to five. This is §3 confirmed from the other side: when space is the
limit nothing can pay, and the moment matter binds instead, an organelle starts to.

**`the_tide` carries 2,222 cells against `the_drift.ron`'s 60**, which is the drift's central defect
(§15.2) fixed by the mechanic rather than by tuning: a reversing current brings back what a constant
one washes off the slide. It gives the holdfast its best score, 671.

**The drift is not redundant**, which was worth measuring rather than assuming. It is still the best
world for `drifter` (176), `stalker` (280), `predator` (166) and `marble` (341) — the weakest bodies
in the library do least badly on the emptiest slide, which is its own finding and not a flattering
one.

**`the_shallows` did not work.** Cilium 280, chemosensor 176, photosensor 280: unchanged, all three
still paying nowhere. A gradient in space was the obvious missing ingredient and it was not
sufficient. That moves the sensor trio to the front of the queue rather than settling it, and §14 is
the reason to expect more from a second attempt than from this one — nothing in this engine could
swim forward until `14.7`, so every motility number older than that fix was taken on a body that
could not move, and the genomes have not been revisited since.

### 16.2 The hoarder has never survived a night, so its economics have never been measured

`the_short_night` failed at its stated job and returned something better than success.

Swept across every period and floor tried — and the ancestor lives through all of them:

```text
    period  floor   ancestor   hoarder   sponge
      2000      0        975         0        0
      2000    128        954         0      788
      2000    256        955         0      781
      1000    128        978         0      835
      4000    256        944         0      805
```

**`hoarder.mm` reaches zero at every setting**, while `sponge.mm` — a *dearer* body carrying no
battery at all — survives every one of them. It is therefore neither the depth of the night nor the
cost of the cell. The battery does not work.

That sharpens §11.3's "storing against the dark still does not pay" into something falsifiable, and
corrects how §11 has been read: the hoarder was never losing a contest about storage economics,
because it has never lived long enough to hold one. **Fixing the genome comes before pricing the
vacuole**, and it means `lean`'s 407 is the vacuole earning its osmotic exemption rather than
earning anything by storing.

A floor of zero also culls `sponge`, which is `seasons`' fault exactly — a dark phase below the
extinction knee. The shipped world uses 128, an eighth of full daylight, where the ancestor keeps
954 of its 1,082 and a body as dear as the sponge's still lives.

### 16.3 What has not moved, and it is the thing that matters

**The reference is ahead in 78 of the 92 matchups that were a contest.** Nine worlds instead of
five, four of them built specifically to reward machinery the autotroph does not carry, and the
ancestor still wins 85% of the matrix. `parasite` — the ancestor plus a touch sensor and a junction
port, whose junction mechanism has never once fired — now wins eight of the nine worlds.

That is §1 refusing to be routed around, and it should be read as the decisive argument for what to
do next. Worlds change *what* is scarce. They cannot change the fact that **respiration is the only
income and one organelle sets its rate**, so every other entry in the catalogue competes on upkeep
alone and the cheapest sufficient body wins wherever it is put. Four new kinds of scarcity bought
one organelle a payoff, and it was the one whose function is osmotic rather than metabolic.

The order the panel now argues for:

1. **A second income source.** Lysis on the spike's free `control[1]`, and a wound that leaks
   (§10.2, §12.2). Until something other than the mitochondrion appears in the income expression,
   no world can make a specialist pay and no price can either.
2. **Fix `hoarder.mm`**, then re-cut nothing — `the_short_night` is already the instrument.
3. **The sensor trio, on bodies that can move.** §14.7 repaired the engine and the genomes have not
   been rewritten against it; `the_shallows` is now waiting for them.

### 16.4 The parasite was never a parasite, and the deterrent was never deterring

`parasite.mm` wins eight of the nine worlds and should not win any. Its books are worse than the
reference's — net 906 `Q10` a tick against 950 — and its genome is 346 bytes against 227, so it
earns less and copies slower. It scores 958 of 1000 in the soup. Something outside the ledger was
paying for it, and finding out what took three measurements, two of which killed an obvious answer.

**It has never injected anything, and that is still true.** §8 recorded this and it holds on the
current tree: the `#infect` gene branches on `OGET` of the junction port, `sensing::read_sensor` has
no arm for `OrganelleType::JunctionPort`, so it falls through to `_ => None` and `.unwrap_or(0)`
hands the genome a zero for ever. The `connected` label is unreachable and the `INJECT` loop behind
it has never executed. Confirmed by event log rather than by reading: `first foreign injection` is
`None` after 12,000 ticks of a mixed slide.

**The receptor key is not a lock. It is a price tag.** This is the part worth internalising, because
it makes an obvious fix a non-fix. In `CellHost::join`, `matched` has exactly one use:

```rust
let matched = key == cells.key[j];
let cost = junction::join_cost(&config.junctions, matched, target_membrane);
```

The junction is then written regardless. A mismatched `JOIN` **succeeds**; it merely costs more. So
widening the key from its 7 bits to 8 would halve the odds of the cheap path and leave the forced
path untouched — it would make a brute-forcer pay *more often*, not stop it. Any argument that the
key protects a colony has to go through the price, because there is nothing else there.

**What it actually does is force junctions.** `first forced junction` at tick 500, and 2,636 live
junction ends across 1,512 cells at the end of the run. A junction takes a slot at *both* ends and
tethers the pair, so a cell that spends its life joining strangers with wrong keys is filling their
slots and dragging them about. That is a parasitism — squatting and entanglement rather than writing
to a nucleus — and it is the one the engine actually produced, as against the one its author wrote.

**And the deterrent that was supposed to price it was doing nothing.** `JunctionConfig`'s own
comment claimed two orders of magnitude between a consensual join and a forced one made
"brute-forcing 128 keys a real decision rather than a formality". Swept:

```text
    forced penalty     0x     1x     4x    16x    64x
    parasite share    953    958    950    578    482
```

**Zero and the shipped value are indistinguishable.** A forced join cost 48 energy against a cell
holding about 111 and earning 0.88 a tick, so it could afford one roughly as often as its 87-tick
expression cycle came round: the penalty sat under the budget of the only genome that ever paid it.
At 64x — where it can never afford one at all — the parasite falls to 482, which is its ledger
exactly. **Its entire advantage was the junctions.**

`join_forced_penalty` is now `Q10_ONE * 32`, sixteen times what it was. Sixteen and not sixty-four
because the stated gate is "a real decision", not "an impossibility": the parasite still leads, and
forcing is now something a genome saves up for. The change cannot touch a colony — a clonal lineage
shares its key and pays `join_base_cost`, which is untouched — and a thick membrane still multiplies
it, so `marble.mm` at `param 255` costs an attacker ten times what a default 24 does.

### 16.5 What the sixteenfold actually bought, which is not what it was aimed at

Re-run, nine worlds, three seeds. `parasite` before and after:

```text
             soup  thicket   dusk  seasons  drift   lean  night  shallows   tide    best  wins
    before    958      551    624     n/c-    884    552    752       872    869     958     8
     after    578      625    521      277    715    519    662       672    492     715     7
```

The target was hit. Its best falls 958 to 715, the soup 958 to 578, the tide 869 to 492 — and the
touch sensor and junction port fall with it in the organelle table, from 958 to 715, because
`parasite` was the only carrier of either. **`distinct_winners` goes 3 to 4**: the panel now names
four different genomes best-in-some-world (`parasite`, `sponge`, `sentinel`, `oscillator`) where it
named three.

Two things it did that were not aimed at, and both are worth more than the intended effect.

**The parasite got hardier where the world is lean.** It now survives `seasons` at 277 where it was
`n/c` — extinct at every seed — and its spread widens from 407 to 438. Not spending its budget
forcing junctions is worth more in a world that kills than the junctions ever were. A deterrent that
bites hardest where energy is scarcest makes the genome that pays it *better* at scarcity, which is
not a thing the price list can express and is worth remembering before pricing anything else.

**And the space it vacated went to the reference, not to the other strategies.** The ancestor is
ahead in 80 of 93 contested matchups, against 78 of 92 before — 84% to 86%. Knocking down the
second-best promoted the *first*, not the third.

That last line is §1 arriving again and it is the argument for what to do next. While respiration is
the only income and one organelle sets its rate, every intervention that costs a challenger
something hands the difference to whoever carries least, which is always the reference. Pricing can
redistribute among the losers. It cannot make a second way of earning a living, and until there is
one the shape of this matrix is fixed.

Two things this leaves open, and the first is not a balance question:

* **`read_sensor` has no junction-port arm.** Until it does, no genome can tell whether it is
  joined, `parasite.mm`'s infection half is dead code, and the whole of SPEC §8.2's conjugation
  channel is unreachable from the ISA. This is the single cheapest unblocking in the document.
* **Whether forcing should be able to fail at all**, rather than always succeeding at a price. That
  is a §8.2 question and not one to settle by tuning a constant.

---

## 17. Dormancy, and where the energy was actually going

§1 says respiration is the only income and every other organelle is a pure cost. This section is
the other half of that sentence, which nobody had measured: **what the cost is made of**, and
what a cell can do about it.

### 17.1 The breakdown

The per-tick bill in `metabolism.rs` is four terms:

```
upkeep = metabolic_floor + organelle upkeep + turgor_cost(solute) + leak_cost(energy)
```

Measured on a five-organelle body, energy per tick, with the share of the total:

| condition | floor | organelle | turgor | leak | total |
|---|---|---|---|---|---|
| 400 sugar, 400 energy | 0.016 (3.6%) | **0.419 (96.0%)** | 0.002 | 0.000 | 0.437 |
| no sugar, 400 energy | 0.016 (3.6%) | 0.419 (96.4%) | 0.000 | 0.000 | 0.435 |
| torn down to two, 400 sugar | 0.016 (5.2%) | 0.204 (68.3%) | **0.079 (26.5%)** | 0.000 | 0.299 |
| 400 sugar, **4000 energy** | 0.016 (0.0%) | 0.419 (1.3%) | 0.002 | **31.250 (98.6%)** | 31.687 |

Three things fall out, and two of them corrected a claim made in this conversation before it was
measured.

**Organelle upkeep is 96% of an idle cell's bill.** Not the floor, not turgor. §9a asked "do
organelles cost too much?" and answered no on the grounds that halving the column moved nothing;
that answer stands, but the reason it stands is not that the column is small. It is 96% of the
bill and halving it still moved nothing, which is a statement about what the slide runs out of
(§3) rather than about the column.

**Tearing down raises turgor.** Row three is the trap: dropping from five organelles to two cut
organelle upkeep by half and cut the *total* by only a third, because the vacuole that went was
sequestering solute and the quadratic charge in §6 came back. A teardown that keeps the vacuole
saves more than one that does not — which is the opposite of the intuition that a dormant cell
should shed everything, and it explains a non-monotonic survival series (856, 985, **919**, 1093)
that had looked like noise.

**A cell cannot bank its way to a long sleep.** Row four: at 4,000 energy the leak above
`energy_reserve` is 31.25 a tick, seventy times the whole normal bill. Storing against the dark
is not merely unprofitable (§11.3 measured that); above the reserve it is *actively destructive*.
Any dormancy that works has to lower the burn rate, because raising the reserve is not available.

### 17.2 `control[0]` is not a throttle, and that is why this is a table

The obvious mechanism — scale an organelle's upkeep by its throttle — is wrong, and the audit
that shows why is the substance of the change. `control[0]` is four different things:

| what it is | types | reader |
|---|---|---|
| a **throttle** | mitochondrion, chloroplast, chemosynthetic granule, lysosome, diazosome | `capacity_by_pathway`, `digestive_capacity_by_pathway`, `fixation_capacity` |
| an **effort** | spike, holdfast, exoenzyme, cilium, flagellum, shell | `spike_reach`, `holdfast_effort`, `cilium_power` |
| a **selector** | chemosensor and pH sensor (*which chemical*), oscillator (*phase*), nucleus (*copy fidelity*), membrane (*permeability*) | `chem_index`, `oscillator_phase`, `nucleus_fidelity` |
| **unread** | vacuole, photosensor, touch sensor, junction port, lipid droplet | — |

A blanket rule would have priced a chemosensor by which chemical it happened to watch:
`chem_index` reads a raw index, so a sensor set to chemical 3 carries `control[0] == 3`, which as
a `Q10` fraction is three parts in a thousand. It would have slept for free.

So the rule is **a type's upkeep may follow `control[0]` only where closing `control[0]`
surrenders the service**, stated as `organelle::THROTTLEABLE` and held to the catalogue by a test.
Five types qualify. The reaching six pass the rule and are excluded anyway: they are already
retracted when idle, so including them would not help a sleeping cell — it would hand a permanent
discount to every armed cell that is not currently stabbing, which is a question about ambush and
not about night.

The vacuole is the near miss worth naming. It *looks* throttleable and is not: both of its
services — `sequestered` and the room it adds in `interior_capacity` — read `param` and ignore
`control[0]` entirely, so a closed vacuole would keep its solute out of the turgor reckoning,
keep its cytoplasm, and pay less for both. Making it honest means gating both together, which is
a change to what every cell in the world can hold.

### 17.3 What it buys, and what it cannot reach

`upkeep_throttled` is three quarters of a throttleable type's line; the remaining quarter is
basal. Two identical bodies in the dark, one with its chloroplast and mitochondrion shut:

```
awake  1,191 ticks
asleep 1,659 ticks          +39%
```

The ceiling on that number is arithmetic and worth writing down, because it is the reason this is
a night and not a season. For the engulfer's loadout:

```
nucleus 56       0.125   copy fidelity, not a throttle — cannot sleep
chloroplast 100  0.086   sleeps
vacuole 120      0.066   wants to stay open (see 17.1)
lysosome 100     0.064   sleeps
mitochondrion 50 0.041   sleeps
membrane 24      0.039   permeability, not a throttle — cannot sleep
```

The throttleable three are 0.191 of a 0.437 bill and three quarters of that is reachable, so the
best a cell can do is cut about a third. Add the un-throttleable half of the loadout to the leak
ceiling in 17.1 and the shape of the mechanism is fixed: **dormancy in this engine is a lower burn
rate, never a stopped clock.** A spore is not reachable and should not be promised.

### 17.4 Why it is not exploitable

No anti-cheat was needed, and the reason is the same fact that makes the table small: the word
that cuts a mitochondrion's upkeep cuts its respiration, and the word that cuts a chloroplast's
cuts its photosynthesis. **A cell cannot idle and go on earning.** Sleeping is only ever correct
when there was nothing to earn, which is exactly when it should be.

Build matter is still sunk, so a hoard of shut organelles is locked-up matter in a world where
matter is conserved — and the basal quarter means carrying is never free, which is the pressure
§12.1 measures (818 cells at four organelles, 666 at six, none at eight).

### 17.4a When a gate pays, which is narrower than it looks

Two genomes were written against this mechanism and they disagree, and the disagreement is the
generalisable part.

`genomes/sleeper.mm` gates a chloroplast on **carbon dioxide** and wins 5 of 5 seeds in
`the_lean_water`. `genomes/nightjar.mm` gates the same organelle on **light** and loses on every
configuration measured — every eye size, every threshold, every night depth, every chloroplast
size. Darkening the night made it *worse*, which rules out the obvious explanation.

> **A throttle gate pays when its input is absent, and loses when its input is merely low.**

Carbon dioxide is either in the cell or it is not, so shutting the chloroplast when it is gone
costs exactly zero income and the saved upkeep is clear profit. Light is a continuum: below any
threshold a genome can name the chloroplast is still working, just less, so the gate trades real
fixation for upkeep every time it fires. No threshold repairs that, because the only light level
at which shutting is free is exactly zero.

There is a second constraint, and this is the first place in the project where it binds rather
than being a truism: **a sensor must cost less than the decision it informs.** `nightjar.mm`'s
first draft carried a param-40 photosensor at 28 `Q10` a tick, paid at noon as well as at
midnight, against a param-60 chloroplast's 42 `Q10` a tick saveable and only while dark. It went
extinct by tick 3,000. `read_sensor`'s ambient-light path never reads `param` at all, so that eye
was buying nothing whatsoever — anything watching only ambient light should build one at param 0.

### 17.5 The number to settle

Three quarters is a guess with a reason, not a result. The quarter that stays basal is doing real
work — it is what keeps "park sixteen closed organelles" from being free — but nothing has
measured whether a quarter is the right size of it, or whether the reachable third is enough to
change what wins in `the_short_night`. That is a `mm_core::balance` question and it is the open
item this section leaves behind.

The prediction, for whoever runs it: this should not move a single shipped genome, because every
one of them leaves its metabolic controls wide open and a full throttle is an exact identity. If
the panel moves, something is wrong with the identity rather than with the balance.

---

## 18. A meal is four compartments, and two of them were being thrown away

§17.4a states the law that a gate pays on an absent input, not a low one. This section is the
other half of the same investigation: not *when* to eat, but **what eating is worth**, which
turned out to be much less than the mechanism implied.

### 18.1 What one swallowed cell delivered

One engulfer, one median prey — mass 60, charge 400, twenty units of cytoplasm:

```text
  eater before   energy 400   substrate  0   mass 200
  eater after    energy 211   substrate 53   mass 200
  gains from the meal:   substrate +53,   mass +0
  prey charge 400 units:  dissipated
```

Two holes, and neither was a balance question.

**The charge was destroyed.** A cell is four compartments and three of them crossed — cytoplasm
as itself, body as carrion, minerals as themselves — while the charge died with the victim. Set
against what the rest of the meal is worth, that is not a rounding: 400 units destroyed against
about 37 gained once the flesh is digested and burnt. **A predator was burning an order of
magnitude more energy than it took.**

And it was already inconsistent with the engine. `JXFER` with `what == 0` has moved `cells.energy`
straight across a junction since M7, bounded only by what the sender holds. A parasite could drink
a host's charge through a straw; a predator that swallowed the same cell whole got nothing.

**`mass +0`.** The lysosome only ever made fuel — `CARRION -> pathway.substrate`, full stop — so a
predator was permanently *fuel-rich and brick-poor*. That is precisely what a late-introduced
`engulfer.mm` looks like as it dies: energy 490 and rising, mass stuck at 98, under its own divide
weight of 140 and under the two-to-one bulk gate it needs to take another meal. **It was not
starving. It could not grow.**

Meanwhile the holdfast's filter has had `capture_efficiency` — "fraction of captured detritus that
becomes structural matter" — all along. The sessile guild ate bricks and the predatory guild ate
fuel, and only one of them could build a body out of a meal. That asymmetry was never argued for;
it fell out of the two organelles being written at different times.

### 18.2 The two dials

`digestion_structural_share` (1/2) splits what digestion recovers between structural matter and
burnable substrate. `engulf_charge_recovery` (1/8) keeps a share of the victim's charge instead of
dissipating it. Both are `EcologyConfig`, so neither is an ISA bump — the same class as
`bleed_rate` — and both ship **on**, because §2's whole complaint is that this project lands
mechanisms defaulted to zero and then wonders why the slide is a monoculture.

An eighth rather than the whole charge for two reasons. The physical reading is "some of it
survives the meal", not all — a predator does not harvest ATP. And at the whole 400 one meal is
nine hundred ticks of upkeep, which is a runaway, and worse it makes the lysosome optional: a
predator living on charge alone needs no gut, which *removes* mechanism rather than adding it.

### 18.3 The wall, which is the half the engine cannot supply

Growth is capped at `q10(membrane.param) + membrane.control[1]`. Every shipped genome carries the
ancestor's membrane of 24 — a target of twenty-four units against organelles weighing over a
hundred — so `room` is negative every tick and no amount of structural matter becomes body. **The
engine makes the brick available; wanting somewhere to put it is the genome's business.**

Measured on one cell: with membrane 24 a fed predator holds sixteen units of structural matter and
grows by nothing. With membrane 200 the same meal takes it from mass 130 to 146. I4 holds either
way — matter with nowhere to go stays in the cytoplasm rather than being destroyed.

And on a slide, which is the case that matters, dropping the predator into 3,297 settled ancestors:

| `engulfer.mm` | outcome |
| --- | --- |
| membrane 24 | 15 cells, then **extinct by t=12,000** |
| membrane 200 | 15, 8, 7, 7, 9, **11 at t=28,000**, 215 meals, mass p90 206, still climbing |

Nothing else changed — same body, same mouth, same gut. It compounds because of the two-to-one
bulk gate: a predator that can grow qualifies for larger prey, and one that cannot is stuck eating
whatever is under half its own build weight forever, which in a settled slide is the empty set.
**The wall is what turns a meal into the ability to take the next one.**

### 18.4 What this does not fix

`stalker.mm` still dies on introduction, and it is not close: **11,220 wounds and 0 meals.** It
stabs constantly and gains nothing, because a wound leaks only when `bleed_rate` is non-zero and
that is still 0 — and turning it on was measured not to save it either, because what leaks is
matter and matter is not income (§1). Charge recovery makes that gap *wider*, not narrower:
swallowing now yields a compartment that stabbing cannot reach. Whether that is the right ladder —
`FEEDING.md` §4 argues ownership of the kill is the whole game, which says yes — or too steep, is
the open question this section leaves.

### 18.5 What is unresolved in the dials themselves

**The brick share is global.** A lysosome's `control[0]` is its throttle and `control[1]` its
pathway, so there is no word left for a cell to say "make me bricks today". If that matters it
wants a field on `Pathway` rather than a third control word.

**It moves the scavengers too.** Any lysosome digesting carrion now gets half bricks, which halves
`scavenger.mm`'s fuel yield. That is a real change to a shipped strategy and it is the reason the
panel has to be re-cut.

**Neither number is a result.** A half and an eighth are first cuts with reasons, not measurements.
`mm_core::balance` decides them.

---

## 19. §1's books measure the engine, not the meal

§1's table is the one most of this document reasons from, and its central observation — *"the
books of every shipped organism have the same top line"*, a `gross` of 1,200 across all fourteen —
is a property of the instrument rather than of the economy.

**`books` computes `gross` from the mitochondrion's respiratory capacity.** It walks the loadout,
finds the mitochondria, multiplies throughput by the substrate's latent yield, and stops. That is
what the engine *could* burn if it were fed, and it carries no term at all for where the fuel came
from. Every shipped genome builds a `param 50` mitochondrion, so every shipped genome reads the
same number **whatever it eats**. The flatness is not evidence that nothing earns differently; it
is the column being about the engine.

The dish compounds it: one founder, alone, in a lit and otherwise empty world. A weapon there is
pure cost by construction, because there is nothing to use it on. `docs/ZOO.md` §10.11 records
what that cost — the 25-to-45-per-cent "deficit" the armed genomes carry in §1 is the price of an
option the measurement gives them no way to exercise, and four mechanisms were built to close a
gap that closes on its own the moment there is prey in front of them.

### 19.1 What they actually acquire, which is almost nothing

`economy_probe::what_every_loadout_earns_with_something_to_eat` measures acquisition instead of
capacity: twelve founders of each against twenty-four ancestors, 30,000 ticks, reported per
**cell-tick** so a lineage is not flattered by having grown. Only the focal lineage can digest, so
the slide-wide ecology counters are its own.

```text
  genome       slide  focal  upkeep  eaten/ct  scaveng  drawn  swallowed
  scavenger      798    228     309         0        0      0          0
  sentinel       518    492     497         1        1      0          0
  engulfer       919     15     621         0        0      0          0
  hunter         871      0       0         0        0      0          0
```

**No shipped genome derives measurable income from eating.** The best of them, `sentinel.mm`,
takes 492 of 518 cells on the slide while acquiring **one `Q10` per cell-tick against an upkeep of
497** — two parts in a thousand of its own bill.

### 19.2 So the sentinel is not a predator, it is a weapon that clears neighbours

It wins, and it does not win by feeding. What a spike does that pays is *kill*, and a dead
neighbour is one fewer claim on the light, the carbon and — on a slide where 190 divisions are
refused per birth (`docs/ZOO.md` §10.3) — the room. The meal is incidental; the vacancy is the
income. That is consistent with the wound counts, which are enormous where the armed lineage wins:
1,059,194 on `the_open_water` and 547,737 on `archipelago_control`, against 126 swallowings on the
soup.

Which is worth stating plainly because it changes what "the food web has a second level" would
mean. There is no trophic transfer here to speak of. There is competitive exclusion by violence,
which looks like predation in the census — the guild columns count spikes, not meals — and is a
different thing in the books.

**A caveat on the harness.** The `ancestor` row of that table reads a focal cohort of zero, and it
is not extinction: `Phylogeny::found` merges by fingerprint, so seeding the same genome as both
prey and focal gives one root and `Cohort` cannot tell the two arms apart — its own documentation
says so. Reading the ancestor against itself needs `found_distinct`, which is what the arena uses
and this probe does not.


---

## 20. Economy 2, and how it was chosen

*The first economy published under `crates/mm-core/src/economy.rs`. Economy 1 is every number
this document measured up to §19; it is frozen in `crates/mm-core/economies/1.ron`, and the
mechanism tests still run on it. Economy 2 is what ships.*

### 20.1 What changed, and the one finding each answers

| parameter | economy 1 | economy 2 | answers |
| --- | ---: | ---: | --- |
| `ecology.kill_feeds_killer` | off | **on** | §19 — a spike kill fed the water; the winning armed lineage ate 1 `Q10` per cell-tick against an upkeep of 497 |
| `ecology.engulf_crowd_relief` | 0 | 256 | ZOO.md §10.3 — a grown slide is cells stuck at one mass, so twice-the-bulk was never met |
| `ecology.engulf_ratio_floor` | 2.0 | 1.25 | the least a mouthful falls to for a pinned victim |
| `founder_chloroplast` | 60 | **0** | ZOO.md §3 — every founder was handed a chloroplast, so every lineage began a plant |
| `metabolism.rates.throughput_per_param` | 32 | **64** | §1 — one rate for both engines meant every lit cell fixed more than it could burn, so food was redundant to it |
| `ecology.crowding_damage` | 0 | 16 | ZOO.md §10.2 — a jammed slide was a photograph |

`photosynthesis_per_param` is new and stays at economy 1's rate. Its existence is what makes the
fourth row possible: with one shared rate, doubling it doubles photosynthesis too and nothing
changes. Now a param-50 mitochondrion burns more than a param-60 chloroplast fixes — a lit cell is
limited by its light, and the spare capacity is something only food can fill
(`tests/autotrophy.rs`: a fed plant earns nothing more at economy 1's rates, over a fifth more once
there is room). `senescence` is new and stays at zero — see 20.3.

### 20.2 How the values were chosen: three rounds of the regime matrix

Eight worlds, seven archetypes seeded together (`ghoul.mm` and `stalker.mm` added to the five of
ZOO.md §5), 60,000 ticks, one seed per world. "Present" is a lineage at 50‰ or more. One seed per
world, so read the shape, not the units.

```text
                                      present  monocultures  extinct   eaten   soup turnover
  economy 1                                18        2          0        ~800        588
  round 1  photosynthesis halved            —      3 of 6       2           —          —
           ... and light occlusion          —      4 of 6       2           —          —
  round 2  r1  kill feeds, crowd engulf    16        3          0        ~680          —
           r2  ... no free chloroplast     15        4          0        ~450          —
           r3  ... mitochondrion x2        20        2          0     ~23,700          3
           r4  ... senescence 3072         11      1 of 6       2      ~2,650          —
           r5  ... light occlusion          9      5 of 6       2      ~6,150          —
  round 3  r3 + senescence 512             15      0 of 6       2     ~31,000        166
           r3 + senescence 1024            13      3 of 7       1     ~31,000        251
           r3 + crowding damage 16         20        2          0     ~24,000         54   <- economy 2
```

Three things this table says, in order of how much they matter.

**Every uniform cut emptied a world.** Halving photosynthesis — the obvious way to make a plant
light-limited — took `seasons` and `the_scattering` to zero and the armed lineages with them, on
both draft arms. So did senescence at every strength tried, and light occlusion. That is
ZOO.md §10.5's rule again, met three more times: a cost everybody pays lands on the costliest
loadout and the dimmest world first. The same gap opened from the other side — *more* room in the
mitochondrion rather than *less* light — costs nobody anything, and is a scale economy only an
eater can use. It is the only one of the six that raised the count of lineages present.

**Meals went up thirtyfold.** 800 cells eaten across the eight worlds in economy 1, about 24,000
in economy 2, nearly all of it from the mitochondrion row: a full stomach is finally worth more
than a chloroplast's ration. The engulfer, which had never held ground anywhere, holds 5–25% on
four worlds.

**The turnover lever is the one that costs only the jammed.** r3 alone left the soup at three
deaths per million cell-ticks — a photograph. Senescence fixed that and killed the dim worlds,
because in a dim world every cell is poor. Crowding damage charges only cells pressed against
their neighbours: the soup went to 54, nothing went extinct, and on that slide five strategies
coexist, the sentinel at 9% and the engulfer at 25%.

### 20.3 What stays off, and why that is not §1's habit

`senescence` (`tests/senescence.rs`) and `light_occlusion` are built, tested and at zero. Not to
protect a measurement taken without them — economy 2 moved every number this document quotes —
but because measured *with* economy 2 each one emptied worlds. They are parameters for a scenario
about ageing or about shade to ask for, and candidates for economy 3 once something makes the dim
worlds richer.

### 20.4 The goals, both economies, ten seeds

`tests/goals.rs`, eight worlds by ten seeds by 60,000 ticks, the seven archetypes seeded together.
Economy 1 was run from the commit before economy 2 was published.

```text
                                       economy 1      economy 2
  more than one way to live            10 of 10       10 of 10
  the ranking differs by world         10 of 10        9 of 10
  something lives by eating             0 of 10        0 of 10     (as tightened; see below)
  a hunter holds its own                2 of 10        9 of 10     <- the one that moved
  the slide turns over                  9 of 10        8 of 10

  cells eaten, all 80 bouts                 745         67,351
  lineages present per world, mean         1.99           2.35
  monocultures (one lineage ≥ 950‰)      27 of 80       23 of 80
  engulfer present                          0             24
  sentinel present                         17             15
  stalker / ghoul present                 0 / 1          1 / 0
```

**The one that moved is the one that mattered.** Economy 1 had an armed lineage on the slide as
often as economy 2 does — seventeen bouts against fifteen — but in only two seeds did it share a
world with anything being eaten; it held ground by killing and leaving the body to the plants.
Economy 2's armed lineages eat, in nine seeds of ten, and the engulfer — present nowhere before —
is present in a quarter of all bouts. Meals are up ninetyfold.

**Two of the five do not discriminate, and that is information about the goals.** Economy 1
already held more than one way to live and a ranking that differed by world, which is
ZOO.md §10.15's finding — the library *was* differentiated, by plants and filter feeders.

**"Something lives by eating" did not discriminate either, until it was tightened, and then
neither economy passes it.** As first written it counted any lineage mostly without a
chloroplast, which an osmotroph or a plant gone pale in the shade satisfies; both economies
passed ten of ten. It now also asks that the lineage mostly carry a lysosome or a spike. Re-run
on both, all 160 bouts: **not one lineage, at any share, on any world, lives without light.** The
nightly run is red on this goal, and it is meant to be — it is the next thing the economy has to
make possible, and it is said below.

### 20.5 What is still missing, as findings

- **The roaming hunter.** `stalker.mm` — eyes, cilia and a spike — is present in one bout of
  eighty. ZOO.md §10.13's diagnosis stands: on a slide this crowded the prey is already touching
  you, so a touch sensor (`sentinel.mm`) does the job for a third of the upkeep. A roamer needs a
  world sparse enough to search and rich enough to feed one, and the library has nothing between
  the soup and `the_scattering`'s cliff. That is a scenario to author next, not a price to move.
- **The pure heterotroph.** `ghoul.mm` — the scavenger without a chloroplast — holds nowhere in
  either economy. Economy 2 lets a mitochondrion burn more than light can supply, but a cell with
  *no* light income has to cover its whole bill from carrion, and carrion is now mostly eaten by
  whoever made the kill. The engulfer is the heterotroph that lives — it carries a chloroplast and
  tops up.
- **Turnover on the big rich slides.** `the_open_water` settles at 13–19 deaths per million
  cell-ticks and the soup at 14–84: crowding damage at 16 is enough to keep most worlds moving and
  not those. The parameter starving it is `crowding_damage` against `split_pressure` on slides
  where light is uniform and plentiful.

---

## 21. Living without light, and economy 3

### 21.1 What the goals were counting

`heterotroph_probe::what_the_pale_lineages_are` opened up the lineages §20.4's first "lives by
eating" goal had found living without light. They were **hulks**: in every lineage the cells with
an active mitochondrion were the cells with an active chloroplast, and the rest — 60 to 80 per cent
of some lineages — had neither. Old (median age five to six and a half thousand ticks, against a
generation of about 250), inert, spending an endowment nothing replaces. Every goal that counted
cells counted them. The goals now count **working cells** only, and a heterotroph is a working cell
that burns what it did not fix: an active mitochondrion, no active chloroplast — swallowed,
digested or absorbed, all three are eating.

And `place_community` founded cohorts by SimHash fingerprint, which two different genomes can share:
`osmotroph.mm` and `sponge.mm` did, and every count for one was the count for both. A light-free
cohort folded into a plant one can never read as living without light. Two labels are two lineages
now.

### 21.2 Four ways to live without light, and why none of them did

`heterotroph_probe`, economy 2, each body followed to its death:

| body | eats | what happened | why |
| --- | --- | --- | --- |
| `ghoul.mm` | carrion | dead within 2,000 ticks, seeded or introduced | a carrion-eater sees a neighbour die every few thousand ticks; it needs a meal every ninety |
| devourer (engulfer, no chloroplast) | whole cells | as a built, fed adult, a few dozen meals then dead by 4,000 | a jammed slide divides about once per 24,000 ticks a cell: a vacancy refills too slowly to feed a predator that cannot move |
| stabber (sentinel, no chloroplast) | whole cells | ate thousands, and dwindled | 644 of 677 born were killed and eaten by their own kind: a spike hits everything in reach |
| `osmotroph.mm` | dissolved sugar | gone by the first sample | since economy 2 a plant burns everything it fixes and spills almost nothing |

A kin-counting touch reading (would have been ISA 17) was built for the stabber and reverted: it
turned the cannibalism into starvation, because in a jam a daughter stays beside her mother for
ever and a mother who will not stab near kin never stabs again. A sessile spike cannot live beside
its own offspring, whatever it can sense.

### 21.3 The estuary, and the osmotroph that lives in it

Every one of those failures was a want of food *flow*. Every world in the library fed its cells
light and minerals only, so the only food was what plants made, and a heterotroph's constraint
bound everywhere at once. `scenarios/the_estuary.ron` is the place where it binds loosest — the
soup with a river of dissolved sugar along one edge — and getting a lineage to live there found
four more faults, each by following a cell to its death:

1. **The genome hoarded.** It ate sixty sugar a cycle and divided at the ancestor's threshold; a
   daughter is born with half her mother's cytoplasm and no organelles, so she inherited a turgor
   bill and forty units to pay it with. It eats what it can burn now and divides at 255.
2. **The daughters grew before they could eat.** Growth is automatic and costs energy, and in open
   water a newborn grew from mass 15 to 230 while her mitochondrion waited for carbon the growth
   kept taking. The engine is built first now and carbon is eaten sparingly. (A plant's daughter is
   born into a jam, where growth is frozen, and never finds this out.)
3. **The river made a dead zone.** It carried sugar and no oxygen, and the cells living on it used
   the oxidant up and starved holding food they could not burn — what an over-fed river mouth does
   in the world. The river carries oxygen too now.
4. **The bay started empty.** The river took thousands of ticks to reach most of it, and in three
   seeds of ten no founder landed close enough. It starts as a river that has always been flowing
   leaves it.

Alone with plants, the osmotroph then holds 252 working cells, a quarter of the bay, steady to
t=60,000. In the full community it is also prey — where an armed lineage thrives, it is smaller.

### 21.4 The goals, and the dial that will not satisfy all five

The nine-world goals on economy 2 with the estuary, ten seeds by 60,000 ticks, counted by working
cells:

```text
  more than one way to live      10 of 10
  the ranking differs by world    7 of 10
  something lives by eating       7 of 10     osmotroph.mm in the estuary; 0 of 10 before it
  a hunter holds its own         10 of 10
  the slide turns over            5 of 10     the open water is a near-photograph in nine seeds,
                                              and the estuary the second one in four
```

The estuary cost the turnover goal: a fed, lit, still bay jams like the soup. Five things were
tried, each over ten seeds, and **none was shipped**, because each traded one goal for another:

```text
                                   ranking   eating   turnover
  economy 2 + estuary (ships)       7/10      7/10      5/10
  crowding damage 40                3/10     10/10      5/10
  crowding damage 48                3/10     10/10      8/10
  crowding damage 64                3/10     10/10     10/10
  light occlusion 32 (eight worlds) 2/10       —        9/10
  a tidal estuary                     —     worse       worse   (filter feeders take the bay)
  a turbid estuary (light 512/384)    —        —        worse   (osmotrophs 80%, nothing dies)
```

**The finding: along the crowding-damage dial, turnover and the ranking pull against each other.**
A cheap jam is what keeps `the_lean_water` a filter feeder's world — sponges sit in place and are
the first thing a jam cost charges — and it leaves the calm, rich worlds frozen. A dear jam turns
every world over, lets the osmotroph hold the estuary in every seed and the hunters thrive, and hands
the plant one world too many: in every seed that failed at 64, the plant won seven of nine where the
goal allows six. Economy 2 stays published, because the ranking goal is the one that asks the
question this project was rebuilt to answer — whether the winners are anything but plants.

That is where the parameter search was stopped, deliberately. Crowding damage 64 with a mildly
turbid estuary (light 768) turned the bay over in every seed and had the sentinel winning it in four,
and was still short on the ranking; going on from there would have been tuning a world until a goal
passed, which `CLAUDE.md` says not to do. What would actually resolve it is a mechanism rather than a
number: a turnover cost that does not fall on sessile filter feeders first, or a way for the open
water — the one world that is a near-photograph in every economy tried — to stop jamming.

### 21.5 What is still missing

- **The roaming hunter.** `stalker.mm` holds ground in almost no bout. A roamer needs a world sparse
  enough to search and rich enough to feed it; nothing in the library is between the soup and
  `the_scattering`'s cliff.
- **A predator that lives without light.** The osmotroph eats what is dissolved; nothing yet makes
  a living by catching other cells with no light income of its own. 21.2 says why the sessile ones
  cannot, and a motile one has not been written against economy 2's mitochondrion.
- **The open water** settles near a photograph under every economy tried.
- **Turnover without a uniform cost** — 21.4.

---

## 22. The whole library, light per area, and the worlds that are frozen by construction

### 22.1 The goals are asked of every curated world

They were asked of nine hand-picked worlds, "one of each kind". A goal about whether the ranking
differs by world should not depend on somebody's choice of which worlds to ask, so `tests/goals.rs`
now uses the same twenty-one curated worlds as `acceptance_no_degenerate_optimum`, kept in step
with `scenarios/` by `the_library_list_is_the_scenarios_directory`. Every threshold kept the
fraction it was written as; "at most one world in eight may be a photograph" is now exactly that.

### 22.2 Light per area, built and measured

`MetabolicRates::light_per_area` bounds what a cell can fix by the light falling on its footprint,
`pi * radius^2` — a plant limited by light per area, literally. At 480 a mass-60 cell with the
library's param-60 chloroplast sits exactly at its own limit and a young plant of mass thirty fixes
about three fifths of that (`tests/autotrophy.rs`). With crowding damage at 64, twenty-one worlds,
ten seeds:

```text
                                     variety  ranking  eating  hunter  turnover
  crowding 64                         10/10    10/10    10/10   10/10    2/10
  crowding 64 + light per area 480    10/10    10/10    10/10   10/10    1/10
```

and under the second `the_scattering` fell to a median of one cell and `the_slow_gyre` to none. A
cap on what a plant can fix is a cost every plant pays, and it lands on the dimmest worlds first —
§10.5's rule once more. It stays a parameter, at zero.

### 22.3 Economy 3: crowding damage at 64

Over the whole library the trade §21.4 found on nine worlds disappears — the ranking holds at ten
seeds of ten either way — and what is left is the comparison:

```text
                                  variety  ranking  eating  hunter  turnover
  economy 2 (crowding 16)          10/10    10/10    7/10    10/10    0/10
  economy 3 (crowding 64)          10/10    10/10   10/10    10/10    2/10
```

so economy 3 is published with `crowding_damage` at 64 and nothing else moved. It does cost one
world: `the_slow_gyre`, which economy 2 keeps at about 2,400 cells, is dying under it.

### 22.4 Three worlds that do not turn over under any economy tried

```text
                        photographs, of ten seeds     why
  the_marbles                  9–10                   rigid, thick-walled cells (membrane 255) that
                                                      barely press on each other, so crowding damage
                                                      hardly reaches them — the world exists to show
                                                      that picture
  the_short_night              8–9                    a day/night slide whose cells, fed by day, sit
                                                      out the night and do not die
  the_slow_gyre               (dying)                 a median of zero cells at 60,000 ticks
```

With three of twenty-one frozen in most seeds, "at most one in eight" cannot hold whatever the
rest of the library does. That is the turnover goal's real failure on the whole library, and it is
a property of those worlds' construction, not of a rate: crowding damage cannot reach a rigid cell,
and nothing in the engine ends the life of a cell that can always pay its repair bill — which is
what `senescence` was built for, and why it is the mechanism this points at, with the caveat §20
already recorded: as built, its cost falls on the poor first and it empties the dim worlds.

### 22.5 Economy 4: every cell dies of old age

`senescence` could not end those worlds — it lets a cell pay to mend its age, so the poor die first
and the sated never do. `MetabolicRates::lifespan` ends a cell at a fixed age however well it is
doing (`tests/senescence.rs`), and a lineage lives on through daughters, who start young. Economy 4
is economy 3 with a lifespan of 40,000 ticks. The goal was also corrected first: a world that has
died out now counts against "the slide turns over", because a 24,000-tick lifespan passed it in
every seed by emptying three worlds and the goal skipped empty ones.

All twenty-one curated worlds, ten seeds by 60,000 ticks:

```text
                                       variety  ranking  eating  hunter  turnover  worlds that die out
  economy 2                             10/10    10/10    7/10    10/10    0/10     none
  economy 3 (crowding 64)               10/10    10/10   10/10    10/10    2/10     slow gyre 7/10
  economy 3 + light per area 480        10/10    10/10   10/10    10/10    1/10     scattering, slow gyre
  economy 3 + lifespan 24,000           10/10    10/10   10/10    10/10   (10/10)   scattering 10, slow gyre 10, seasons 5
  economy 4 (lifespan 40,000)           10/10    10/10   10/10    10/10   10/10     scattering 9, slow gyre 10
```

(The 24,000 row's turnover was taken before the goal counted extinct worlds; under the corrected
goal its three dead worlds fail it.)

**What economy 4 costs, said plainly.** Two worlds die out: `the_slow_gyre`, which economy 3's
crowding damage already emptied in seven seeds of ten, and `the_scattering`, whose cells at its
light cliff divide less than once in forty thousand ticks. Both are counted against the turnover
goal and are inside its one-in-eight tolerance. Economy 2 keeps both alive and freezes nearly half
the library. Both worlds were calibrated against economy 1's numbers — `the_scattering`'s light was
chosen to hold 190 cells "close to the cliff", and holds about twenty-five since economy 2 — and the
re-measurement this economy asks for is of them: whether they should be re-authored for the economy
that ships, or kept as the worlds that it cannot sustain.

### 22.6 Economy 5: a plant limited by the light on its area, and the worlds re-measured

Economy 5 is economy 4 with `light_per_area` at 640: a cell of mass forty or more with the
library's chloroplast is never bound, and a young plant of mass thirty fixes four fifths of what
its chloroplast could. (At 480, binding on every plant below mass sixty, it emptied the dim worlds —
22.2.) And the two worlds that died under economy 4 were re-measured, as publishing an economy asks:

- **`the_slow_gyre`'s night, 96 to 256.** Its header asks for night to be "a poor living rather than
  no living". At 96 that was true of economy 1; under economies 3 and 4 the slide died in every
  seed, and at 256 it holds 1,350–1,480 cells through the night.
- **`the_scattering`, left as authored.** It exists to be sparse — about 190 cells, food that has to
  be found — and under economies 2 to 5 that regime no longer exists: extinct at light 384, a few
  thousand filter feeders at 416, seven and a half thousand at 512. A world whose cells divide less
  than once in forty thousand ticks cannot coexist with a lifespan. Making it bright enough to live
  would make it not the scattering. It is the world this economy cannot sustain, and the goals
  count it against itself.

`senescence` at 256 was measured with the rest and is not in economy 5: it emptied `seasons` in
seven seeds of ten, because the cells that overwinter are the poorest on the slide and this form of
ageing charges the poor first — the fifth measurement to say so.

```text
                         variety  ranking  eating  hunter  turnover  worlds that die out
  economy 4               10/10    10/10   10/10   10/10    10/10    scattering 9, slow gyre 10
  + senescence 256        10/10    10/10   10/10   10/10     9/10    scattering 10, seasons 7
  economy 5               10/10    10/10   10/10   10/10    10/10    scattering 10, seasons 1
```

### 22.7 Where this was stopped, and the two decisions left open

**Senescence at 64.** Measured nowhere at full length; at 256 it emptied `seasons` (22.6), and every
strength tried before that emptied a dim world. It stays at zero in economy 5.

**`the_scattering`, re-authored by a different route — measured, not shipped.** Its purpose is a
sparse slide where food has to be found, and under a lifespan its light cliff cannot hold one
(22.6). A scarce *mineral* can: phosphorus is needed only by the nucleus, does not diffuse, and
returns to the water at death, so it caps how many cells can breed without starving them of
light. At full light, three seeds each, under economy 5 with senescence at 64:

```text
  phosphorus per square    cells           turnover   notes
  4096 (as seeded)          —              —          (the light-limited world: extinct)
  1024                     8,300–8,800      108–142   not sparse; the stalker holds 3–9%
   256                     7,900–8,900      117–138   not sparse
    64                     1,070–1,410       29        sparse, five or six strategies
    16                     1,055–7,500      29–56     one seed escapes the cap
```

At 64 it is alive, sparse and varied — and its turnover sits at 29, one under the goal's bar,
because in a well-fed sparse world almost every cell dies of old age and a 40,000-tick lifespan
puts the floor at about 25. Closing that gap means shortening the lifespan (24,000 emptied
`seasons`) or moving phosphorus and lifespan against the very goal that would judge them. That
is calibration against the measurement, and it is where the parameter search was stopped.

So two decisions are left for whoever owns the worlds, not for a sweep: whether `the_scattering`
becomes a phosphorus-limited world (and the turnover goal's bar is reconsidered for sparse,
long-lived ones), or stays the light cliff economy 5 cannot sustain; and whether senescence is
wanted at all now that a lifespan does its job without falling on the poor.
