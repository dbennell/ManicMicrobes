; osmotroph.mm — a cell that lives on what the plants throw away.
;
; `ancestor.mm` without its chloroplast, eating sugar out of the water instead of making it. Every
; plant in the library excretes its surplus (`#grow` in `ancestor.mm` emits sugar back to the
; water each cycle), so a slide of plants is a slide awash in dissolved food that nothing was
; built to eat. Bacteria living on algal exudate are the commonest heterotrophs there are; this is
; the slide's first.
;
; The cheapest body that can make a living without light: a nucleus to copy itself with and a
; mitochondrion to burn what it absorbs. No stomach, no weapon, nothing to see with. Whether that
; is a living is a question about the economy — how much the producers spill, and how much a
; mitochondrion can do with it — and `tests/goals.rs` is where it is asked.
;
; Measured, economy 2 (`heterotroph_probe::does_an_osmotroph_live`, five worlds, 40,000 ticks):
; it does not. One cell on the soup lasted to t=30,000; everywhere else the lineage was gone by the
; first sample. Economy 2 gave the mitochondrion more room than the chloroplast fills, so a plant
; now burns everything it fixes and spills almost nothing — the change that let predators eat is
; the one that took this cell's food away. `docs/ECONOMY.md` §20.5.

        EXPRESS #build
        EXPRESS #feed
        EXPRESS #grow
        EXPRESS #divide
        HALT

; ---------------------------------------------------------------- build the body

        GENE    #build
        IMM     40              ; param
        IMM     1               ; nucleus
        IMM     1               ; slot 1
        BUILD
        IMM     50
        IMM     2               ; mitochondrion
        IMM     2
        BUILD
        RET

; ---------------------------------------------------------------- feed: food, air, bricks

        GENE    #feed
        IMM     60
        IMM     8               ; sugar — the plants' surplus, and the whole of this cell's income
        EAT
        DROP
        IMM     40
        IMM     14              ; oxidant, to burn it with
        EAT
        DROP
        IMM     16
        IMM     4               ; carbon, to build a body out of
        EAT
        DROP
        RET

; ---------------------------------------------------------------- excrete

        GENE    #grow
        IMM     255
        IMM     13              ; peroxide, out
        EMIT
        DROP
        IMM     255
        IMM     11              ; and the carbon dioxide it breathes, which plants eat
        EMIT
        DROP
        RET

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
