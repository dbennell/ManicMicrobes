; ghoul.mm — the first genome in the library that does not carry a chloroplast.
;
; `docs/ECONOMY.md` §1 measured that `gross` income is a flat **2,400 across all fourteen shipped
; genomes**, and the reason is that every one of them builds a chloroplast: each "strategy" in
; `genomes/` is the ancestor plus a bill. `docs/ZOO.md` §2.5 draws the conclusion — a chloroplast
; is strictly dominant while light is free, so the fitness gradient over loadouts points at
; *shedding* organelles and never at adding one.
;
; That argument has an exception and the library never shipped a genome to take it. On
; `the_vent.ron` and `the_black_smoker.ron` light is not contested, it is **absent** past the
; disc — which is exactly why those are the only two worlds where the autotroph finishes at zero
; (`docs/ZOO.md` §5.3). A chloroplast there is upkeep against no income at all, and `scavenger.mm`
; pays it anyway because it is the ancestor with a lysosome bolted on.
;
; So this is `scavenger.mm` with the chloroplast build removed and nothing else changed. It should
; lose everywhere there is light — that is the control, and it is the whole point of shipping it
; unchanged in every other respect — and it should beat the scavenger wherever the light does not
; reach. If it does not, then §2.5's "a chloroplast is strictly dominant" is stronger than free
; light alone explains, and that is worth knowing.
;
;   mm-cli match genomes/ghoul.mm genomes/scavenger.mm --ticks 20000
;
        EXPRESS #build
        EXPRESS #digest
        EXPRESS #feed
        EXPRESS #grow
        EXPRESS #divide
        HALT

        GENE    #build
        IMM     40
        IMM     1
        IMM     1
        BUILD
        ; No chloroplast. `scavenger.mm` raises one here at param 60, in slot 3, and in the dark
        ; that is an organelle's upkeep bought against nothing. Slot 3 is left empty rather than
        ; filled with something else, so the only difference between the two genomes is an
        ; absence and a comparison between them measures one thing.
        IMM     50
        IMM     2
        IMM     2
        BUILD
        RET

; ---------------------------------------------------------------- the lysosome
;
; Slot 6, throttle wide open. A lysosome's control 0 is its digestion rate.

        GENE    #digest
        IMM     90
        IMM     11              ; lysosome
        IMM     6
        BUILD
        IMM     255
        IMM     2
        SHL                     ; 1020, near full throttle
        ZERO
        IMM     6
        OSET
        RET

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

        GENE    #grow
        IMM     255
        IMM     13
        EMIT
        DROP
        IMM     8
        IMM     8
        EMIT
        DROP
        RET

        GENE    #divide
        ONE
        ZERO
        OGET
        IMM     100
        CMP
        ONE
        ADD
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
