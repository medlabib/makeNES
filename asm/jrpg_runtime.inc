; Native contact encounter: exploration freezes until victory or defeat.
; All transitions are controller-driven; held buttons never repeat turns.
jrpg_foes_remain:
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

jrpg_reward_tonic:
    lda battle_tonics
    cmp #9
    bcs @done
    inc battle_tonics
@done:
    rts

jrpg_begin_battle:
    stx battle_enemy
    inc interact_cnt
    lda #0
    sta battle_guard
    lda #ST_BATTLE
    sta state
    lda #SFX_TALK
    jsr play_sfx
    jsr ppu_off
    lda #0
    jsr clear_nt
    lda #<JRPG_TITLE
    sta ptr
    lda #>JRPG_TITLE
    sta ptr+1
    lda #4
    jsr print_center
    lda #<JRPG_STATS
    sta ptr
    lda #>JRPG_STATS
    sta ptr+1
    lda #8
    jsr print_center
    lda #<JRPG_GUARD
    sta ptr
    lda #>JRPG_GUARD
    sta ptr+1
    lda #18
    jsr print_center
    lda #<JRPG_ACTIONS
    sta ptr
    lda #>JRPG_ACTIONS
    sta ptr+1
    lda #22
    jsr print_center
    lda #<JRPG_DEFEND
    sta ptr
    lda #>JRPG_DEFEND
    sta ptr+1
    lda #24
    jsr print_center
    jsr jrpg_draw_battle
    jmp ppu_on

jrpg_battle_frame:
    lda pad_new
    and #PAD_A
    bne @attack
    lda pad_new
    and #PAD_B
    bne @tonic
    lda pad_new
    and #PAD_SELECT
    bne @guard
    jmp jrpg_draw_battle
@guard:
    lda #1
    sta battle_guard
    inc battle_turns
    lda #SFX_TALK
    jsr play_sfx
    jmp jrpg_draw_battle
@tonic:
    lda battle_tonics
    beq @draw
    lda lives
    cmp #HEAL_LIFE_CAP
    bcs @draw
    dec battle_tonics
    inc lives
    lda lives
    cmp #HEAL_LIFE_CAP
    bcs @counter
    inc lives
    jmp @counter
@attack:
    ldx battle_enemy
    lda battle_guard
    clc
    adc #1
    sta tmp
    lda #0
    sta battle_guard
    lda battle_wins
    cmp #3
    bcc @damage
    inc tmp
@damage:
    lda e_hp,x
    sec
    sbc tmp
    beq @victory
    bcc @victory
    sta e_hp,x
    lda #SFX_ATTACK
    jsr play_sfx
@counter:
    inc battle_turns
    jsr hurt_player
@draw:
    jmp draw_sprites
@victory:
    inc battle_turns
    lda #0
    sta e_hp,x
    sta e_alive,x
    inc kill_cnt
    lda battle_wins
    cmp #9
    bcs @reward
    inc battle_wins
@reward:
    jsr jrpg_reward_tonic
    ldx #2
    jsr add_score
    lda #SFX_WIN
    jsr play_sfx
    lda #ST_PLAY
    sta state
    lda #30
    sta invuln
    jsr ppu_off
    jsr draw_room
    jsr draw_sprites
    jmp ppu_on

; Isolated OAM layout: four stat digits on one scanline, two actors
; on another, one guard indicator; never overlap the room sprites.
jrpg_draw_battle:
    jsr hide_sprites
    ldy #0
    lda lives
    jsr jrpg_digit
    ldx battle_enemy
    lda e_hp,x
    jsr jrpg_digit
    lda battle_tonics
    jsr jrpg_digit
    lda battle_wins
    jsr jrpg_digit
    sty oam_i
    lda #72
    sta tmp
    lda #104
    sta tmp+1
    lda #SPR_PLAYER
    sta tmp+2
    lda #0
    sta tmp+3
    jsr draw16
    lda #168
    sta tmp
    lda #104
    sta tmp+1
    ldx battle_enemy
    lda e_type,x
    cmp #$20
    bne @ordinary
    lda #SPR_BOSS
    bne @actor
@ordinary:
    lda #SPR_ENEMY
@actor:
    sta tmp+2
    lda #$41
    sta tmp+3
    jsr draw16
    ldy oam_i
    lda #159
    sta oam,y
    lda battle_guard
    clc
    adc #$30
    sta oam+1,y
    lda #2
    sta oam+2,y
    lda #124
    sta oam+3,y
    rts

; A=digit, Y=next OAM byte.
jrpg_digit:
    clc
    adc #$30
    sta oam+1,y
    lda #79
    sta oam,y
    lda #2
    sta oam+2,y
    tya
    asl
    asl
    asl
    asl
    clc
    adc #36
    sta oam+3,y
    iny
    iny
    iny
    iny
    rts

JRPG_TITLE:   .byte "ENCOUNTER",0
JRPG_STATS:   .byte "HP      FOE     TONIC    XP",0
JRPG_GUARD:   .byte "GUARD",0
JRPG_ACTIONS: .byte "A ATTACK    B TONIC",0
JRPG_DEFEND:  .byte "SELECT GUARD",0
