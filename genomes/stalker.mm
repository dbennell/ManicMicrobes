; stalker.mm — a predator that finds its dinner by the light dinner cannot help giving off.
;
; Three genomes in `genomes/` are the same lineage at three stages of discovery, and this is the
; third. `hunter.mm` carries a spike and no stomach, and pays for its neighbours' lunch.
; `predator.mm` adds the stomach, and killed its own daughters until its weapon was turned down
; to a sixtyfourth. `sentinel.mm` adds a badge and a touch sensor, and can tell its children from
; its dinner — so it carries the weapon at full extension again. All three of them are blind.
;
; This one has eyes. A cell's emission is accumulated from what it actually paid as it paid it,
; so a fed, metabolising cell is a warm one and there is nothing it can do about that. The
; photosensor reads the metabolic band as a magnitude and a gradient, and this genome does the
; one thing `drifter.mm` never does: it connects the sensor to the thrusters.
;
;   #hunt is four instructions. Thrust along x is the glow's gradient along x; thrust along y is
;   its gradient along y. That is the whole of the behaviour.
;
; Measured on the same body with and without those four instructions, starting five squares from
; a crowd of nine over a hundred and twenty ticks: blind ends **eighteen** squares away, steered
; ends **one**. Same cilia, same power, same everything else.
;
; **The signature was a homing sense and not a searching one, and ISA 16 changed that.** `em_range`
; is six squares and is a limit on *cost*: the near sense is a scan, so its price grows with the
; square of its range. Started twenty squares out, this genome used to read a gradient of exactly
; zero and sit perfectly still while the blind version at least wandered.
;
; `#hunt` now reads the far sense as well — the coarse lattice of `mm_core::glow`, thirty-two
; squares of reach at block resolution, for a cost that does not depend on how crowded the slide
; is. So it finds what is near sharply and what is far roughly, which is what an eye is for. It
; still does not *search*: with nothing glowing anywhere in reach both terms are zero and it sits,
; and a run-and-tumble is still the thing nothing in `genomes/` does.

        EXPRESS #build
        EXPRESS #eyes
        EXPRESS #fins
        EXPRESS #dress
        EXPRESS #arm
        EXPRESS #digest
        EXPRESS #watch
        EXPRESS #hunt
        EXPRESS #feed
        EXPRESS #grow
        EXPRESS #divide
        HALT

; ---------------------------------------------------------------- the body

        GENE    #build
        IMM     80              ; nucleus: 640 bytes
        IMM     1
        IMM     1
        BUILD
        IMM     55
        IMM     3               ; chloroplast
        IMM     3
        BUILD
        IMM     50
        IMM     2               ; mitochondrion
        IMM     2
        BUILD
        RET

; ---------------------------------------------------------------- eyes
;
; Both sensors are small — 24 rather than the 40 they started at — and the cilia are 60 rather
; than 80. Every one of them is upkeep every tick against a lineage that was already the dearest
; in `genomes/`, and at the larger sizes this reached three descendants where four is the bar.
; What a sensor's `param` buys is not range, which is `em_range` and is the scenario's business;
; it is how much of the reading survives, and this genome needs a direction rather than a number.
;
; Slot 4 the photosensor — which reads ambient light on 0..2 and other cells' emission on 3..8,
; because a photosensor detects electromagnetic radiation and a cell's glow is the same physics
; as the sun's. Slot 7 the touch sensor, for the badge, which is `sentinel.mm`'s trick and the
; only reason the spike can be carried out.

        GENE    #eyes
        IMM     24
        IMM     8               ; photosensor
        IMM     4
        BUILD
        IMM     24
        IMM     9               ; touch sensor
        IMM     7
        BUILD
        RET

; ---------------------------------------------------------------- fins
;
; Two cilia on perpendicular mounts. A cilium's direction is `control[1]`, four bits of angle, so
; a mutation turns it a little rather than reversing it. Slot 6 at angle 0 pushes along +x and
; slot 8 at angle 12 along +y — which is what makes steering two independent scalars rather than
; an arctangent nobody can compute in this instruction set.

        GENE    #fins
        IMM     60
        IMM     6               ; cilium
        IMM     6
        BUILD
        IMM     60
        IMM     6               ; cilium
        IMM     8
        BUILD
        ZERO
        ONE                     ; control 1 — mount angle
        IMM     6
        OSET
        IMM     12
        ONE
        IMM     8
        OSET
        RET

; ---------------------------------------------------------------- colours

        GENE    #dress
        IMM     211
        SETBADGE
        RET

; ---------------------------------------------------------------- the weapon

        GENE    #arm
        IMM     80
        IMM     12              ; spike
        IMM     5
        BUILD
        RET

; ---------------------------------------------------------------- the stomach

        GENE    #digest
        IMM     70
        IMM     11              ; lysosome
        IMM     9
        BUILD
        IMM     255
        IMM     2
        SHL
        ZERO
        IMM     9
        OSET
        RET

; ---------------------------------------------------------------- friend or foe
;
; `sentinel.mm`'s, unchanged, including the test that is easy to leave out: a cell touching
; nobody reads a badge of zero, which differs from its own, so without the first branch a
; solitary cell arms permanently and pays the dearest upkeep in the catalogue to menace open
; water.

; **It asks the touch sensor how many things are in reach, and it used to ask what the nearest one
; was wearing.** That looked equivalent and was not, and the difference is the whole of why this
; genome had never wounded anything in any run. "Nobody there" reads as a badge of zero — and so
; does *somebody wearing nothing*, which is every cell `World::place_founders` seeds and every
; genome in this library but two. So the guard against menacing open water was also a guard
; against attacking anything that had not chosen a badge, and the weapon was never drawn.
;
; Measured, eight of these among eight `ancestor.mm` over eight thousand ticks: from 0 cell-ticks
; with a spike out and 0 wounds, to a predator that draws on a stranger and puts the spike away
; for its own children. It is still far more selective than the kin-blind `predator.mm`, which is
; the point — that one is armed on 7,980 ticks of 8,000.
;
; Found by a dial sweep in which making the weapon eight times cheaper to hold changed the
; population by not one cell, which can only happen if the cost was never charged.
; `economy_probe::whether_the_armed_lineages_ever_draw` is the guard and `docs/ECONOMY.md` §4a is
; the account. Reading 0 is `TouchReading::contacts` and has been there since M3 — nothing needed
; building; the genome was asking the wrong question of a sensor that could already answer the
; right one.
        GENE    #watch
        ZERO
        IMM     7               ; touch reading 0: how many are in reach
        OGET
        JMPZ    kin             ; nobody in reach
        IMM     3
        IMM     7               ; reading 3: the nearest one's badge
        OGET
        IMM     24              ; membrane reading 24: my own badge.
                                ; **It has moved twice now.** The membrane's scalars are laid out
                                ; *after* the chemical readings, so widening the table shifts
                                ; every reading past them: 21 originally, 22 when dinitrogen
                                ; landed at ISA 11, 24 when calcium and carbonate landed at
                                ; ISA 12. That is what the version stamp is for, and it is the
                                ; one sharp edge of adding a chemical.
        ZERO                    ; slot 0, the membrane
        OGET
        CMP
        JMPZ    kin
        IMM     128
        IMM     2
        SHL                     ; 512
        ZERO
        IMM     5
        OSET
        RET
kin:
        ZERO
        ZERO
        IMM     5
        OSET
        RET

; ---------------------------------------------------------------- hunt
;
; The four instructions. Everything else in this genome exists to make them affordable.

        GENE    #hunt
;
; Near first, far if near says nothing. ISA 16 gave the photosensor a second sight — readings
; 9..14, the coarse lattice of `mm_core::glow` — and the two are a real choice rather than one
; being better: 3..8 resolve a direction *to the cell* out to six squares, 9..14 resolve one *to
; the block* out to thirty-two. This genome wants both, and in that order, because a sharp
; bearing on something touching is worth more than a blurred one on something distant.
;
; The near sense was this gene's whole content and it is why the header's warning existed:
; "Started twenty squares out, this genome reads a gradient of exactly zero and sits perfectly
; still while the blind version at least wanders." On `the_scattering.ron`, where an ancestor
; settles near 190 cells on 65,536 squares, twenty squares out is the *normal* distance to the
; nearest other cell. The far reading is what that world was waiting for.
;
; Written as near + far summed rather than as a branch, which is deliberate and cheaper: when
; something is close the near term is large and dominates, and when nothing is close it is
; exactly zero and the far term is all there is. That is a fallback with no test in it.

        IMM     7               ; near: metabolic glow, gradient along x
        IMM     4
        OGET
        IMM     10              ; far: the same gradient off the lattice
        IMM     4
        OGET
        ADD                     ; saturating, so a near bearing is never swamped by a far one
        ZERO                    ; control 0 — signed power
        IMM     6
        OSET
        IMM     8               ; near: gradient along y
        IMM     4
        OGET
        IMM     11              ; far: the same
        IMM     4
        OGET
        ADD
        ZERO
        IMM     8
        OSET
        RET

; ---------------------------------------------------------------- feed

        GENE    #feed
        IMM     40
        IMM     11
        EAT
        DROP
        IMM     20
        IMM     14
        EAT
        DROP
        IMM     16
        IMM     4
        EAT
        DROP
        RET

; ---------------------------------------------------------------- keep house

        GENE    #grow
        IMM     255
        IMM     13              ; peroxide, out, or respiration poisons it
        EMIT
        DROP
        RET

; ---------------------------------------------------------------- divide

        GENE    #divide
        ONE
        ZERO
        OGET
        IMM     100
        CMP
        ONE
        ADD
        JMPZ    lean
        GLEN
        SETLN
        GLEN
        BUD
        DROP
        ZERO
        SETPA
        ZERO
        SETPB
loop:
        COPYB
        LOOPLN  loop
        SPLIT
lean:
        RET
