; Every new cardinal direction, A or B constitutes at most one action.
; No autonomous AI tick, no subpixel motion, no held-button repeats.
tactics_prepare_turn:
    lda #0
    sta tactics_defending
    sta moving
    sta invuln
    lda pad_new
    and #PAD_A
    bne @commit
    lda pad_new
    and #PAD_B
    beq @movement
    lda #1
    sta tactics_defending
    sta tactics_charge
    bne @commit
@movement:
    lda pad_new
    and #(PAD_R|PAD_L|PAD_U|PAD_D)
    bne @move
    clc
    rts
@move:
    jsr tactics_move
    bcc @no_action
    lda #0
    sta tactics_charge
@commit:
    inc tactics_turns
    sec
    rts
@no_action:
    clc
    rts

tactics_move:
    lda px_lo
    sta tactics_old_x
    lda py
    sta tactics_old_y
    lda pad_new
    and #PAD_R
    beq @left
    lda px_lo
    cmp #224
    bcs @no
    clc
    adc #16
    sta px_lo
    lda #0
    sta facing
    beq @check
@left:
    lda pad_new
    and #PAD_L
    beq @down
    lda px_lo
    cmp #16
    bcc @no
    sec
    sbc #16
    sta px_lo
    lda #1
    sta facing
    bne @check
@down:
    lda pad_new
    and #PAD_D
    beq @up
    lda py
    cmp #208
    bcs @no
    clc
    adc #16
    sta py
    lda #2
    sta facing
    bne @check
@up:
    lda py
    cmp #16
    bcc @no
    sec
    sbc #16
    sta py
    lda #3
    sta facing
@check:
    jsr blocked_at
    bcs @revert
    ldx #MAX_ENT-1
@occupied:
    lda e_alive,x
    beq @next
    lda e_xlo,x
    cmp px_lo
    bne @next
    lda e_y,x
    cmp py
    beq @revert
@next:
    dex
    bpl @occupied
    lda #1
    sta moving
    sec
    rts
@revert:
    lda tactics_old_x
    sta px_lo
    lda tactics_old_y
    sta py
@no:
    clc
    rts

tactics_foes_remain:
    ldx #MAX_ENT-1
@loop:
    lda e_alive,x
    bne @yes
    dex
    bpl @loop
    clc
    rts
@yes:
    sec
    rts

; X=foe, carry set iff cardinally adjacent on grid.
tactics_adjacent:
    lda e_xlo,x
    cmp px_lo
    beq @vertical
    lda e_y,x
    cmp py
    bne @no
    lda e_xlo,x
    sec
    sbc px_lo
    jmp @test
@vertical:
    lda e_y,x
    sec
    sbc py
@test:
    cmp #16
    beq @yes
    cmp #$F0
    beq @yes
@no:
    clc
    rts
@yes:
    sec
    rts

tactics_attack:
    ldx #0
@scan:
    lda e_alive,x
    beq @next
    jsr tactics_adjacent
    bcc @next
    lda tactics_charge
    clc
    adc #1
    sta tmp
    lda #0
    sta tactics_charge
    lda e_hp,x
    sec
    sbc tmp
    beq @kill
    bcc @kill
    sta e_hp,x
    lda #SFX_ATTACK
    jmp play_sfx
@kill:
    lda #0
    sta e_hp,x
    sta e_alive,x
    inc kill_cnt
    ldx #2
    jsr add_score
    lda #SFX_WIN
    jmp play_sfx
@next:
    inx
    cpx #MAX_ENT
    bne @scan
    rts

; Only one foe may damage the player in each enemy phase; others move.
tactics_enemy_turn:
    ldx #0
@loop:
    stx ent_i
    lda e_alive,x
    beq @next
    jsr tactics_adjacent
    bcc @move
    lda tactics_defending
    ora invuln
    bne @next
    jsr hurt_player
    lda state
    cmp #ST_PLAY
    bne @done
    jmp @next
@move:
    jsr tactics_step_enemy
@next:
    ldx ent_i
    inx
    cpx #MAX_ENT
    bne @loop
@done:
    rts

tactics_step_enemy:
    lda e_xlo,x
    sta tactics_target_x
    lda e_y,x
    sta tactics_target_y
    lda e_xlo,x
    cmp px_lo
    beq @vertical
    bcc @right
    sec
    sbc #16
    jmp @try_x
@right:
    clc
    adc #16
@try_x:
    sta tactics_target_x
    jsr tactics_can_enter
    bcs @apply
    ldx ent_i
    lda e_xlo,x
    sta tactics_target_x
@vertical:
    lda e_y,x
    cmp py
    beq @done
    bcc @down
    sec
    sbc #16
    jmp @try_y
@down:
    clc
    adc #16
@try_y:
    sta tactics_target_y
    jsr tactics_can_enter
    bcc @done
@apply:
    ldx ent_i
    lda tactics_target_x
    sta e_xlo,x
    lda tactics_target_y
    sta e_y,x
@done:
    rts

; Candidate for the enemy's tile. C=allowed; ignores its own old tile.
tactics_can_enter:
    lda tactics_target_x
    cmp px_lo
    bne @terrain
    lda tactics_target_y
    cmp py
    beq @no
@terrain:
    lda tactics_target_x
    clc
    adc #8
    sta qx_lo
    lda tactics_target_y
    clc
    adc #8
    sta qy
    jsr class_at
    jsr is_solid
    bcs @no
    ldx #MAX_ENT-1
@occupied:
    cpx ent_i
    beq @next
    lda e_alive,x
    beq @next
    lda e_xlo,x
    cmp tactics_target_x
    bne @next
    lda e_y,x
    cmp tactics_target_y
    beq @no
@next:
    dex
    bpl @occupied
    sec
    rts
@no:
    clc
    rts
