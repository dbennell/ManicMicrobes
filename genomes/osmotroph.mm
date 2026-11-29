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
;
; The engine before the nucleus, and carbon by the spoonful. A daughter is born with no organelles
; and half her mother's cytoplasm, and growth — cytoplasm becoming body — is automatic and costs
; energy. In open water, where nothing presses on her, the first version's daughters spent their
; whole inheritance growing from mass 15 to 230 while the mitochondrion that would have fed them
; waited for carbon the growth kept taking (`heterotroph_probe::one_newborn_osmotroph`). A plant's
; daughter is born into a jam, where growth is frozen, and never finds this out.

        GENE    #build
        IMM     50
        IMM     2               ; mitochondrion first: until it exists, nothing this cell eats is food
        IMM     2
        BUILD
        IMM     40              ; param
        IMM     1               ; nucleus
        IMM     1               ; slot 1
        BUILD
        RET

; ---------------------------------------------------------------- feed: food, air, bricks
;
; Eats what it can burn and no more, and divides only when it can endow a daughter. The first
; version ate sixty sugar a cycle and divided at `ancestor.mm`'s threshold of a hundred, and in
; `the_estuary` its daughters died at twenty to fifty ticks old with sugar inside them and no
; energy (`heterotroph_probe::how_an_osmotroph_dies`): a daughter is born with half her mother's
; cytoplasm and no organelles, so she inherited a turgor bill for the hoard and about forty units
; to pay it with while she built a mitochondrion. A plant never meets this — it does not stockpile
; the sugar it makes.

        GENE    #feed
        IMM     30              ; no more than it can burn — see the note on #divide
        IMM     8               ; sugar, the whole of this cell's income
        EAT
        DROP
        IMM     40
        IMM     14              ; oxidant, to burn it with
        EAT
        DROP
        IMM     6
        IMM     4               ; carbon, sparingly: a newborn that grows before its engine is built starves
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
        IMM     255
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
