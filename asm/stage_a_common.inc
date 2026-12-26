; Shared 6502 primitives for makeNES arcade engines:
; - Simultaneous 2-player controller polling (JOY1 $4016 + JOY2 $4017)
; - Sprite 0 split HUD synchronization
; - Variable-size metasprite renderer with H-flip and OAM slot guard
; - Rotating OAM entity draw scheduler (ent_rot)
; - Signed 16-angle COS_16 / SIN_16 fixed-point lookup tables

JOY2 = $4017

; Poll both controllers simultaneously into joy1_cur/joy1_new and joy2_cur/joy2_new.
; Also mirrors joy1 into pad/pad_new for compatibility with shared menus and replays.
read_pads_2p:
    lda joy1_cur
    sta joy1_prev
    lda joy2_cur
    sta joy2_prev
    lda #1
    sta JOY1
    sta joy1_cur
    sta joy2_cur
    lsr a
    sta JOY1
@p1:
    lda JOY1
    lsr a
    rol joy1_cur
    bcc @p1
@p2:
    lda JOY2
    lsr a
    rol joy2_cur
    bcc @p2
    lda joy1_prev
    eor #$FF
    and joy1_cur
    sta joy1_new
    sta pad_new
    lda joy1_cur
    sta pad
    lda joy2_prev
    eor #$FF
    and joy2_cur
    sta joy2_new
    rts

; Place Sprite 0 at (X=8, Y=s0_y) using opaque tile $A8 (or solid HUD marker) behind BG
; so hardware Sprite 0 hit fires reliably on scanline s0_y+1 against the HUD divider bar.
; Input: A = Y coordinate for Sprite 0, X = tile index.
place_sprite0:
    sta oam+0
    stx oam+1
    lda #$20                    ; behind BG so split marker is invisible over solid divider
    sta oam+2
    lda #8
    sta oam+3
    rts

; Wait for Sprite 0 split and apply playfield scroll (play_cam_lo, play_cam_hi, play_scroll_y).
; Only runs when s0_active != 0. Uses bounded spin to stay safe on power-up frames.
wait_sprite0_split:
    lda s0_active
    beq @done
    ldx #0
    ldy #8
@wait_clr:
    bit PPUSTATUS
    bvc @hit_prep
    dex
    bne @wait_clr
    dey
    bne @wait_clr
    rts
@hit_prep:
    ldx #0
    ldy #16
@wait_hit:
    bit PPUSTATUS
    bvs @apply
    dex
    bne @wait_hit
    dey
    bne @wait_hit
    rts
@apply:
    ; Apply playfield nametable bit + scroll X/Y below the fixed HUD band
    lda ctrl_sh
    and #$FC
    ora play_nt_bit
    sta PPUCTRL
    lda play_cam_lo
    sta PPUSCROLL
    lda play_scroll_y
    sta PPUSCROLL
@done:
    rts

; Variable-size metasprite renderer.
; Descriptor format at (meta_ptr): repeating 4-byte tuples (dx, dy, tile, attr), terminated by dx == $80.
; Inputs:
;   meta_ptr (2B): pointer to metasprite table
;   meta_x   (1B): anchor screen X
;   meta_y   (1B): anchor screen Y
;   meta_flip(1B): 0 = normal, $40 = horizontal flip
;   meta_w   (1B): metasprite width in pixels (used when H-flipped, e.g. 16)
;   meta_pal (1B): palette override bits (0..3) OR'd with descriptor attr
; Uses/updates: oam_i (next OAM byte offset; stops if full).
draw_metasprite:
    ldy #0
    ldx oam_i
@loop:
    lda (meta_ptr),y            ; dx or $80 terminator
    cmp #$80
    beq @done
    sta tmp+0                   ; dx
    iny
    lda (meta_ptr),y            ; dy
    sta tmp+1
    iny
    lda (meta_ptr),y            ; tile
    sta tmp+2
    iny
    lda (meta_ptr),y            ; attr
    iny
    ora meta_pal
    eor meta_flip
    sta tmp+3                   ; final attr
    ; Check OAM budget (stop if X >= 252 / wrapped to 0 when non-empty)
    cpx #$FC
    bcs @done
    ; Compute screen Y = meta_y + dy - 1
    lda meta_y
    clc
    adc tmp+1
    sec
    sbc #1
    cmp #232
    bcs @skip                   ; off bottom / wrap clip
    sta oam,x
    lda tmp+2
    sta oam+1,x
    lda tmp+3
    sta oam+2,x
    ; Compute screen X (normal: meta_x + dx; flipped: meta_x + meta_w - 8 - dx)
    lda meta_flip
    beq @no_flip
    lda meta_w
    sec
    sbc #8
    sec
    sbc tmp+0
    clc
    adc meta_x
    jmp @store_x
@no_flip:
    lda meta_x
    clc
    adc tmp+0
@store_x:
    sta oam+3,x
    txa
    clc
    adc #4
    tax
@skip:
    jmp @loop
@done:
    stx oam_i
    rts

; Signed 16-angle cosine and sine tables in [-127..127] (angle 0 = East, 4 = South, 8 = West, 12 = North).
COS_16:
    .byte  127,  117,   90,   49,    0, $CF, $A6, $8B
    .byte  $81, $8B, $A6, $CF,    0,   49,   90,  117
SIN_16:
    .byte    0,   49,   90,  117,  127,  117,   90,   49
    .byte    0, $CF, $A6, $8B,  $81, $8B, $A6, $CF

; Both sports engines keep a rightward attack and swap the teams' roles.
; Physical controller samples stay intact for pause/menu and replay inspection.
.ifdef sports_side
sports_controls:
    lda sports_side
    bne @away
    lda joy1_cur
    sta offense_cur
    lda joy1_new
    sta offense_new
    lda joy2_cur
    sta defense_cur
    lda joy2_new
    sta defense_new
    rts
@away:
    lda joy1_cur
    sta defense_cur
    lda joy1_new
    sta defense_new
    lda two_player
    beq @cpu
    lda joy2_cur
    sta offense_cur
    lda joy2_new
    sta offense_new
    rts
@cpu:
    jmp cpu_offense

; HUD columns 3 and 9 mark the team attacking. The score order never changes.
sports_hud:
    ; Show the objective at the right edge without runtime division.
    lda #'T'
    sta hud_buf+27
    lda #'O'
    sta hud_buf+28
    lda #('0' + MATCH_POINTS / 10)
    sta hud_buf+29
    lda #('0' + MATCH_POINTS .mod 10)
    sta hud_buf+30
    lda two_player
    beq @cpu
    lda #'P'
    sta hud_buf+10
    lda #'2'
    sta hud_buf+11
    jmp @mark
@cpu:
    lda #'C'
    sta hud_buf+10
    lda #'P'
    sta hud_buf+11
    lda #'U'
    sta hud_buf+12
@mark:
    lda #'!'
    ldx sports_side
    bne @right
    sta hud_buf+3
    rts
@right:
    sta hud_buf+9
    rts

; Loss ends the match without advancing the campaign or awarding P1 points.
sports_loss:
    lda #0
    sta next_state
    jmp show_message

STR_LOSS: .byte "MATCH LOST", 0
STR_P2_WIN: .byte "P2 WINS!", 0
.endif
