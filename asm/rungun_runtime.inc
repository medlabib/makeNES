; Independent controller polling. P1 owns transitions, P2 stays in the
; current room and is regrouped at doorway/level boundaries.
rungun_read_pad2:
    lda joy2_cur
    sta rg_pad2_prev
    lda #1
    sta JOY1
    sta joy2_cur
    lsr
    sta JOY1
@read:
    lda JOY1+1
    lsr
    rol joy2_cur
    bcc @read
    lda rg_pad2_prev
    eor #$FF
    and joy2_cur
    sta rg_pad2_new
    rts

rungun_enter_room:
    lda #0
    sta rg_bullet_t
    sta rg_bullet_t+1
    sta rg_p2face
    lda #30
    sta rg_p2inv
    lda px_lo
    clc
    adc #16
    cmp #225
    bcc @x
    lda px_lo
    sec
    sbc #16
@x:
    sta rg_p2x
    lda py
    sta rg_p2y
    jsr rungun_p2_blocked
    bcc @done
    lda px_lo
    sta rg_p2x
@done:
    rts

rungun_foes_remain:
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

; Swap only collision inputs; player 1's world position is restored.
rungun_p2_blocked:
    lda px_lo
    sta rg_save_x
    lda py
    sta rg_save_y
    lda rg_p2x
    sta px_lo
    lda rg_p2y
    sta py
    jsr blocked_at
    lda rg_save_x
    sta px_lo
    lda rg_save_y
    sta py
    rts

rungun_tick:
    lda pad_new
    and #PAD_B
    beq @p2
    lda rg_weapon
    eor #1
    sta rg_weapon
@p2:
    lda two_player
    beq @bullets
    lda rg_p2hp
    beq @bullets
    lda rg_pad2_new
    and #PAD_B
    beq @move
    lda rg_weapon+1
    eor #1
    sta rg_weapon+1
@move:
    jsr rungun_move_p2
    jsr rungun_hurt_p2
@bullets:
    jsr rungun_step_bullets
    lda pad
    and #PAD_A
    beq @second
    lda rg_bullet_t
    bne @second
    ldx #0
    lda px_lo
    sta rg_bullet_x
    lda py
    sta rg_bullet_y
    lda facing
    jsr rungun_spawn
    inc shots_fired
@second:
    lda two_player
    beq @done
    lda rg_p2hp
    beq @done
    lda joy2_cur
    and #PAD_A
    beq @done
    lda rg_bullet_t+1
    bne @done
    ldx #1
    lda rg_p2x
    sta rg_bullet_x+1
    lda rg_p2y
    sta rg_bullet_y+1
    lda rg_p2face
    jsr rungun_spawn
    inc rg_shots_p2
@done:
    rts

rungun_move_p2:
    lda rg_p2x
    sta rg_old_x
    lda rg_p2y
    sta rg_old_y
    lda joy2_cur
    and #PAD_R
    beq @left
    lda rg_p2x
    cmp #223
    bcs @down
    clc
    adc #2
    sta rg_p2x
    lda #0
    sta rg_p2face
    jmp @check
@left:
    lda joy2_cur
    and #PAD_L
    beq @down
    lda rg_p2x
    cmp #17
    bcc @down
    sec
    sbc #2
    sta rg_p2x
    lda #1
    sta rg_p2face
@check:
    jsr rungun_p2_blocked
    bcc @down
    lda rg_old_x
    sta rg_p2x
@down:
    lda joy2_cur
    and #PAD_D
    beq @up
    lda rg_p2y
    cmp #207
    bcs @done
    clc
    adc #2
    sta rg_p2y
    lda #2
    sta rg_p2face
    bne @check_y
@up:
    lda joy2_cur
    and #PAD_U
    beq @done
    lda rg_p2y
    cmp #33
    bcc @done
    sec
    sbc #2
    sta rg_p2y
    lda #3
    sta rg_p2face
@check_y:
    jsr rungun_p2_blocked
    bcc @done
    lda rg_old_y
    sta rg_p2y
@done:
    rts

rungun_hurt_p2:
    lda rg_p2inv
    beq @check
    dec rg_p2inv
    rts
@check:
    ldx #MAX_ENT-1
@foe:
    lda e_alive,x
    beq @next
    lda e_room,x
    cmp room
    bne @next
    lda e_xlo,x
    sec
    sbc rg_p2x
    clc
    adc #10
    cmp #21
    bcs @next
    lda e_y,x
    sec
    sbc rg_p2y
    clc
    adc #10
    cmp #21
    bcc @hit
@next:
    dex
    bpl @foe
    ldx #MAX_EB-1
@orb:
    lda eb_alive,x
    beq @orb_next
    lda eb_x,x
    sec
    sbc rg_p2x
    clc
    adc #6
    cmp #21
    bcs @orb_next
    lda eb_y,x
    sec
    sbc rg_p2y
    clc
    adc #6
    cmp #21
    bcs @orb_next
    lda #0
    sta eb_alive,x
    beq @hit
@orb_next:
    dex
    bpl @orb
    rts
@hit:
    dec rg_p2hp
    lda #60
    sta rg_p2inv
    lda #SFX_DIE
    jmp play_sfx

; A=facing, X=owner-slot. Weapon 0 rifle (longer range),
; weapon 1 cannon (double damage, shorter range).
rungun_spawn:
    sta rg_bullet_dir,x
    lda rg_bullet_x,x
    clc
    adc #8
    sta rg_bullet_x,x
    lda rg_bullet_y,x
    clc
    adc #8
    sta rg_bullet_y,x
    lda rg_weapon,x
    bne @cannon
    lda #24
    sta rg_bullet_t,x
    lda #5
    sta rg_bullet_speed,x
    lda #1
    bne @damage
@cannon:
    lda #12
    sta rg_bullet_t,x
    lda #3
    sta rg_bullet_speed,x
    lda #2
@damage:
    sta rg_bullet_damage,x
    lda #SFX_ATTACK
    jmp play_sfx

rungun_step_bullets:
    ldx #0
@loop:
    stx rg_slot
    lda rg_bullet_t,x
    bne @active
    jmp @next
@active:
    dec rg_bullet_t,x
    lda rg_bullet_dir,x
    bne @left
    lda rg_bullet_x,x
    clc
    adc rg_bullet_speed,x
    bcs @kill_near
    sta rg_bullet_x,x
    jmp @check
@left:
    cmp #1
    bne @down
    lda rg_bullet_x,x
    sec
    sbc rg_bullet_speed,x
    bcc @kill_near
    sta rg_bullet_x,x
    jmp @check
@down:
    cmp #2
    bne @up
    lda rg_bullet_y,x
    clc
    adc rg_bullet_speed,x
    bcs @kill_near
    sta rg_bullet_y,x
    jmp @check
@up:
    lda rg_bullet_y,x
    sec
    sbc rg_bullet_speed,x
    bcc @kill_near
    sta rg_bullet_y,x
@check:
    lda rg_bullet_x,x
    cmp #8
    bcc @kill_near
    cmp #248
    bcs @kill_near
    sta qx_lo
    lda rg_bullet_y,x
    cmp #24
    bcc @kill_near
    cmp #232
    bcs @kill_near
    sta qy
    jsr class_at
    jsr is_solid
    bcc @foes
@kill_near:
    jmp @kill
@foes:
    ldx #0
@foe:
    lda e_alive,x
    beq @foe_next
    lda e_room,x
    cmp room
    bne @foe_next
    ldy rg_slot
    lda rg_bullet_x,y
    sec
    sbc e_xlo,x
    clc
    adc #4
    cmp #24
    bcs @foe_next
    lda rg_bullet_y,y
    sec
    sbc e_y,x
    clc
    adc #4
    cmp #24
    bcs @foe_next
    lda e_hp,x
    sec
    sbc rg_bullet_damage,y
    beq @defeat
    bcc @defeat
    sta e_hp,x
    jmp @kill
@defeat:
    lda #0
    sta e_alive,x
    sta e_hp,x
    inc kill_cnt
    ldx #2
    jsr add_score
    jmp @kill
@foe_next:
    inx
    cpx #MAX_ENT
    bne @foe
    jmp @next
@kill:
    ldx rg_slot
    lda #0
    sta rg_bullet_t,x
@next:
    ldx rg_slot
    inx
    cpx #2
    beq @done
    jmp @loop
@done:
    rts

rungun_draw_coop:
    ; Weapon indices at y=37 and P2 health at y=21.
    ldy oam_i
    lda #37
    sta oam,y
    lda rg_weapon
    clc
    adc #$31
    sta oam+1,y
    lda #2
    sta oam+2,y
    lda #16
    sta oam+3,y
    tya
    clc
    adc #4
    sta oam_i
    lda two_player
    beq @no_p2_status
    ldy oam_i
    lda #21
    sta oam,y
    lda rg_p2hp
    clc
    adc #$30
    sta oam+1,y
    lda #2
    sta oam+2,y
    lda #218
    sta oam+3,y
    lda #37
    sta oam+4,y
    lda rg_weapon+1
    clc
    adc #$31
    sta oam+5,y
    lda #2
    sta oam+6,y
    lda #218
    sta oam+7,y
    tya
    clc
    adc #8
    sta oam_i
@no_p2_status:
    lda two_player
    beq @bullets
    lda rg_p2hp
    beq @bullets
    lda rg_p2inv
    beq @actor
    lda frame
    and #2
    bne @bullets
@actor:
    lda rg_p2x
    sta tmp
    lda rg_p2y
    sta tmp+1
    lda #SPR_PLAYER_B
    sta tmp+2
    lda #1
    ldx rg_p2face
    cpx #1
    bne @attr
    ora #$40
@attr:
    sta tmp+3
    jsr draw16
@bullets:
    ldx #0
@loop:
    lda rg_bullet_t,x
    beq @next
    ldy oam_i
    cpy #248
    bcs @done
    lda rg_bullet_y,x
    sta oam,y
    lda #SPR_ORB
    sta oam+1,y
    lda rg_weapon,x
    clc
    adc #1
    sta oam+2,y
    lda rg_bullet_x,x
    sta oam+3,y
    tya
    clc
    adc #4
    sta oam_i
@next:
    inx
    cpx #2
    bne @loop
@done:
    rts

; Conservative 8-row band occupancy: an 8px sprite touches at most
; two bands. Reject a later sprite if either band is already full.
; This guarantees the hardware eight-per-scanline limit.
rungun_prune_oam:
    lda #0
    ldx #31
@clear:
    sta rg_bands,x
    dex
    bpl @clear
    ldy #0
@sprite:
    lda oam,y
    cmp #239
    bcs @next
    clc
    adc #1
    pha
    lsr
    lsr
    lsr
    tax
    stx rg_band_index
    lda rg_bands,x
    cmp #8
    bcs @skip_pop
    pla
    and #7
    beq @one
    inx
    lda rg_bands,x
    cmp #8
    bcs @skip
    inc rg_bands,x
@one:
    ldx rg_band_index
    inc rg_bands,x
    jmp @next
@skip_pop:
    pla
@skip:
    lda #$FF
    sta oam,y
@next:
    iny
    iny
    iny
    iny
    bne @sprite
    rts
