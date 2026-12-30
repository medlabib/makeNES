; Native close-range fighting: B swings, Down guards contact while
; grounded, A jumps. Three timely swings make the third a heavy strike.
brawler_init:
    lda #0
    sta brawl_remaining
    sta bolt_t
    sta brawl_hits
    sta brawl_swings
    sta brawl_combo
    sta brawl_combo_t
    sta brawl_defeated
    ldy #0
@count:
    lda (ent_ptr),y
    cmp #$FF
    beq @done
    iny
    lda (ent_ptr),y
    and #$E0
    cmp #$60
    beq @next
    inc brawl_remaining
@next:
    iny
    bne @count
@done:
    rts

brawler_attack:
    lda brawl_combo_t
    beq @expired
    dec brawl_combo_t
    jmp @cooldown
@expired:
    lda #0
    sta brawl_combo
@cooldown:
    lda shot_cd
    beq @visual
    dec shot_cd
@visual:
    lda bolt_t
    beq @clear
    dec bolt_t
    jsr brawler_anchor
    jmp @input
@clear:
    lda #0
    sta bolt_alive
@input:
    lda shot_cd
    bne @done
    lda pad
    and #PAD_D
    bne @done
    lda pad_new
    and #PAD_B
    beq @done
    inc brawl_swings
    inc brawl_combo
    lda brawl_combo
    cmp #4
    bcc @timer
    lda #1
    sta brawl_combo
@timer:
    lda #28
    sta brawl_combo_t
    lda #8
    sta shot_cd
    lda #6
    sta bolt_t
    lda #1
    sta bolt_alive
    jsr brawler_anchor
    lda #SFX_SHOT
    jsr play_sfx
    jmp brawler_melee
@done:
    rts

brawler_anchor:
    lda py
    clc
    adc #4
    sta bolt_y
    lda facing
    bne @left
    lda #16
    jsr set_qx
    lda qx_lo
    sta bolt_xlo
    lda qx_hi
    sta bolt_xhi
    rts
@left:
    lda px_lo
    sec
    sbc #8
    sta bolt_xlo
    lda px_hi
    sbc #0
    sta bolt_xhi
    rts

brawler_melee:
    ldx #0
@scan:
    lda e_alive,x
    beq @next
    lda e_type,x
    cmp #$60
    beq @next
    lda e_y,x
    sec
    sbc py
    clc
    adc #14
    cmp #29
    bcs @next
    lda e_xlo,x
    sec
    sbc px_lo
    sta tmp
    lda e_xhi,x
    sbc px_hi
    sta tmp+1
    lda facing
    bne @left
    lda tmp+1
    bne @next
    lda tmp
    cmp #33
    bcs @next
    jmp @hit
@left:
    lda tmp+1
    cmp #$FF
    bne @next
    lda tmp
    cmp #224
    bcc @next
@hit:
    stx brawl_target
    inc brawl_hits
    jsr damage_ent
    lda brawl_combo
    cmp #3
    bne @done
    ldx brawl_target
    lda e_alive,x
    beq @done
    jsr damage_ent
@done:
    rts
@next:
    inx
    cpx #MAX_ENT
    bne @scan
    rts
