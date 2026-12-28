; Shared by the platformer and dungeon engines. No code or RAM without a quota.
.ifdef COLLECT_GOAL
; Draw C and two remaining-item digits on the otherwise unused boss HUD row.
draw_quota:
.ifdef STAGE_COLLECT_GOALS
    ldx level
    cpx #NUM_LEVELS
    bcs @skip
    lda LVL_COLLECT_GOAL,x
    bne @show
@skip:
    rts
@show:
.endif
    lda items_left
    ldx #$30
@tens:
    cmp #10
    bcc @digits
    sbc #10
    inx
    jmp @tens
@digits:
    ora #$30
    ldy oam_i
    sta oam+9,y
    txa
    sta oam+5,y
    lda #'C'
    sta oam+1,y
    lda #29
    sta oam,y
    sta oam+4,y
    sta oam+8,y
    lda #2
    sta oam+2,y
    sta oam+6,y
    sta oam+10,y
    lda #176
    sta oam+3,y
    lda #184
    sta oam+7,y
    lda #192
    sta oam+11,y
    tya
    clc
    adc #12
    sta oam_i
    rts
.endif
