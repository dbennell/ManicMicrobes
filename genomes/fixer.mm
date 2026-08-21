; fixer.mm — the ancestor, with a diazosome, for a world with no nitrogen in it.
;
; `scenarios/the_nitrogen_desert.ron` is the world this exists for, and the pair only makes
; sense together. Every organelle worth building costs nitrogen through
; `OrganelleSpec::build_trace` — a mitochondrion 773, a chloroplast 1082 — and the desert seeds
; almost none of it while seeding dinitrogen in full measure. A diazosome cracks the second into
; the first, and it is the only route in the engine that does.
;
; # The catch, and it is the whole design of the world
;
; **A diazosome costs `nitrogen_trace(1391)`, the largest nitrogen requirement in the
; catalogue.** The fixer costs more of the thing it fixes than anything it would let you build.
; So the desert cannot simply be a slide with no nitrogen — that deadlocks, and nothing on it
; can ever build anything. It is seeded with *just enough to bootstrap*, and the choice the
; world forces is what a lineage spends its one allowance on.
;
; This genome spends it on the diazosome, and builds it **first** — before the nucleus, before
; the chloroplast — because a cell that raises its chloroplast first has spent the nitrogen it
; needed for the fixer and is a dead end that photosynthesises beautifully for one generation.
; `ancestor.mm` is exactly that dead end here, which is why it is seeded alongside as the
; control.
;
; The gene order is the point, and it is the same lesson `sleeper.mm` learned the hard way in
; `docs/ZOO.md` §6.5a: a gene that runs after the one that consumes its input is testing a
; condition its own genome prevents.
;
        EXPRESS #build
        EXPRESS #feed
        EXPRESS #grow
        EXPRESS #divide
        HALT

; ---------------------------------------------------------------- build the body
;
; Runs every tick and is mostly a no-op after the first few: BUILD on a slot that already
; holds what was asked for still costs the matter, so the driver only reaches here while the
; cell is small. A cheaper ancestor would test OTYPE first; this one is written for legibility.

        GENE    #build
        IMM     24              ; param — small on purpose: `trace_cost` scales with it, and in
        IMM     18              ; the desert a large diazosome is one nobody can afford to raise
        IMM     4               ; slot 4
        BUILD
        IMM     40              ; param
        IMM     1               ; nucleus
        IMM     1               ; slot 1
        BUILD
        IMM     60
        IMM     3               ; chloroplast
        IMM     3
        BUILD
        IMM     50
        IMM     2               ; mitochondrion
        IMM     2
        BUILD
        RET

; ---------------------------------------------------------------- feed
;
; Take in what photosynthesis needs and push back what respiration makes. The amounts are
; deliberately larger than one tick's throughput: EAT is clamped to what is there and to what
; the cell can hold, so asking for too much costs nothing but an instruction.

        GENE    #feed
        IMM     40
        IMM     11              ; carbon dioxide, the input to photosynthesis
        EAT
        DROP
        IMM     20
        IMM     14              ; and its oxidant
        EAT
        DROP
        IMM     16
        IMM     4               ; carbon, to build a body out of
        EAT
        DROP
        RET

; ---------------------------------------------------------------- keep house
;
; Respiration exhales a reactive byproduct — chemical 13, peroxide — and above a threshold it
; damages the membrane. A cell that lets it build up ages and dies; one that dumps it into the
; water lives, because peroxide is unstable and decomposes back into carbon dioxide out there,
; which is food again. This gene is the whole difference between this ancestor and
; `ancestor_sloppy.mm`, and it is what M2's selection test measures.
;
; It also dumps surplus sugar, which would otherwise fill the cytoplasm and stop it eating.

        GENE    #grow
        IMM     255
        IMM     13              ; peroxide, out
        EMIT
        DROP
        IMM     8
        IMM     8               ; surplus sugar back to the water
        EMIT
        DROP
        RET

; ---------------------------------------------------------------- divide
;
; The replication loop of SPEC §5.2, guarded by an energy check that now works.
;
; It used to read `JMPNZ enough / HALT / HALT / enough:`, and it guarded nothing. `HALT` yields
; the rest of the *tick* and the instruction pointer has already moved past it, so the two HALTs
; delayed a division by two ticks and then it happened anyway, at any energy at all. Measured on
; `predator.mm`: dividing at 46 energy against its own bar of 200, every fifty-one ticks, each
; one stripping the parent and producing a daughter too poor to build a body. Every shipped
; genome had this, under a comment claiming the guard was worth its instructions.
;
; A forward `JMPZ` over the whole block is the fix. Sleeping is still cheap and still happens —
; the top-level `HALT` after the last `EXPRESS` does it, and did it all along.
;
; The threshold went from 200 to 100 with it, because 200 was never a real number: the branch it
; gated was dead, so nothing ever tested whether the economy could clear it. It cannot. With the
; guard working there is a cliff between 140 and 100 — one founder on `soup.ron` reaches 2 cells
; at 140 and 1,070 at 100.

        GENE    #divide
        ONE
        ZERO
        OGET                    ; membrane slot 0, reading 1: energy
        IMM     100
        CMP                     ; -1 if poor, 0 or 1 if it can afford to divide
        ONE
        ADD                     ; 0 if poor, non-zero if not
        JMPZ    lean            ; too poor — skip the whole copy, do not sleep through it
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
