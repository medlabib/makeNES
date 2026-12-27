; makeNES compact 16x32 1v1 fighting engine (NROM, UNROM 512 / mapper 30, or MMC3 / mapper 4, ca65)
; Simultaneous 2P (JOY1/JOY2) + CPU ladder AI, variable 16x32 metasprites + OAM rotation,
; ROM frame-data combat tables, separate pushbox/hurtbox/hitbox AABBs,
; 8-frame motion input ring buffer (quarter-circle fireball), hitstop + impact sparks,
; zero-sprite BG nametable life bars + 99s BCD timer, best-of-3 round loop,
; story/cutscene/multi-ending support, and 3-song 4-channel APU music.

.include "config.inc"           ; MIRRORING, NUM_LEVELS, optionally PRG_BANKS

.ifndef ROUND_WINS
ROUND_WINS = 2
.endif

.segment "HEADER"
.ifdef MAPPER_2
    .byte "NES", $1A, PRG_BANKS, 0, ($20 | MIRRORING), 0, 0, 0, 0, 0, 0, 0, 0, 0
.elseif .defined(MAPPER_30)
    .byte "NES", $1A, PRG_BANKS, 0, ($E0 | MIRRORING), $18, 0, 0, 0, $09, 0, 0, 0, 0
.elseif .defined(MAPPER_4)
    .byte "NES", $1A, PRG_BANKS, CHR_BANKS, ($42 | MIRRORING), 0, 0, 0, 0, 0, 0, 0, 0, 0
.else
    .byte "NES", $1A, 2, 1, MIRRORING, 0, 0, 0, 0, 0, 0, 0, 0, 0
.endif

PPUCTRL   = $2000
PPUMASK   = $2001
PPUSTATUS = $2002
OAMADDR   = $2003
PPUSCROLL = $2005
PPUADDR   = $2006
PPUDATA   = $2007
OAMDMA    = $4014
JOY1      = $4016

PAD_A      = $80
PAD_B      = $40
PAD_SELECT = $20
PAD_START  = $10
PAD_U      = $08
PAD_D      = $04
PAD_L      = $02
PAD_R      = $01

ST_TITLE    = 0
ST_PLAY     = 1
ST_KO       = 2
ST_MSG      = 3
ST_PAUSE    = 4
ST_END      = 5
ST_CUTSCENE = 6
ST_FINISH   = 7

; Fighter action states
ACT_IDLE   = 0
ACT_WALK   = 1
ACT_CROUCH = 2
ACT_JUMP   = 3
ACT_ATTACK = 4
ACT_HIT    = 5
ACT_BLOCK  = 6
ACT_KO     = 7

FLOOR_Y    = 176                ; top Y of 16x32 standing fighter (feet at Y=208)

SPR_CURSOR = $AF
SPR_FIRE_P = $91
SPR_FIRE_E = $92
SPR_SPARK  = $A0

SFX_SWING  = 0
SFX_HIT    = 1
SFX_BLOCK  = 2
SFX_FIRE   = 3
SFX_KO     = 4

.segment "ZEROPAGE"
frame_done:    .res 1
frame:         .res 1
lag_count:     .res 1
state:         .res 1
pad:           .res 1
pad_prev:      .res 1
pad_new:       .res 1
joy1_cur:      .res 1
joy1_prev:     .res 1
joy1_new:      .res 1
joy2_cur:      .res 1
joy2_prev:     .res 1
joy2_new:      .res 1
ctrl_sh:       .res 1
mask_sh:       .res 1
nmi_tmp:       .res 1
tmp:           .res 4
ptr:           .res 2
msg_ptr:       .res 2
mus_ptr:       .res 2
pal_ptr:       .res 2
meta_ptr:      .res 2
dlg_ptr:       .res 2
dlg_more:      .res 1
cut_idx:       .res 1
cam_lo:        .res 1
cam_hi:        .res 1
play_cam_lo:   .res 1
play_scroll_y: .res 1
play_nt_bit:   .res 1
s0_active:     .res 1
px_lo:         .res 1
px_hi:         .res 1
py:            .res 1
fight_hp1:     .res 1
fight_hp2:     .res 1
fight_round:   .res 1
fight_hits:    .res 1
timer_bcd:     .res 1           ; 99..00 BCD round clock
timer_sub:     .res 1           ; 60-frame divider
state_t:       .res 1
hitstop:       .res 1
level:         .res 1
next_state:    .res 1
two_player:    .res 1
oam_i:         .res 1
ent_rot:       .res 1
meta_x:        .res 1
meta_y:        .res 1
meta_flip:     .res 1
meta_w:        .res 1
meta_pal:      .res 1
sfx_t:         .res 1
sfx_p1_t:      .res 1
sfx_p2_t:      .res 1
sfx_noise_t:   .res 1
cur_song:      .res 1
mus_idx:       .res 1
mus_t:         .res 1
p1_env:        .res 1
p2_env:        .res 1
jingle_mode:   .res 1
jingle_idx:    .res 1
hud_dirty:     .res 1
inp_head:      .res 1
f_idx:         .res 1
opp_idx:       .res 1
score:         .res 4
hiscore:       .res 4

.segment "OAM"
oam: .res 256

.segment "BSS"
f_x:        .res 2
f_y:        .res 2
f_vy:       .res 2              ; signed vertical velocity
f_facing:   .res 2              ; 0 = right, 1 = left
f_act:      .res 2              ; ACT_*
f_hp:       .res 2              ; 0..MAX_HP
f_wins:     .res 2              ; 0..3 round wins
f_move:     .res 2              ; 0..3 current move id
f_mframe:   .res 2              ; frame counter inside move
f_mhit:     .res 2              ; 1 if move already connected
f_stun:     .res 2              ; hitstun/blockstun frames
fb_alive:   .res 2              ; fireball projectile per fighter
fb_x:       .res 2
fb_y:       .res 2
fb_dir:     .res 2              ; 0 = right, 1 = left
spark_t:    .res 1
spark_x:    .res 1
spark_y:    .res 1
inp_buf_p1: .res 8              ; 8-frame motion input ring buffer for P1
inp_buf_p2: .res 8              ; 8-frame motion input ring buffer for P2
hb_x:       .res 1              ; temp hitbox/hurtbox scratch
hb_y:       .res 1
hb_w:       .res 1
hb_h:       .res 1
db_x:       .res 1
db_y:       .res 1
db_w:       .res 1
db_h:       .res 1
ai_cd:      .res 1
ai_pad:     .res 1
hud_row1:   .res 32
hud_row2:   .res 32
str_buf:    .res 16
story_flags:.res 8

.segment "LEVEL"
level_ram: .res 1024

.segment "CODE"

reset:
    sei
    cld
    ldx #$40
    stx $4017
    ldx #$FF
    txs
    inx
    stx PPUCTRL
    stx PPUMASK
    stx $4010
    bit PPUSTATUS
@v1:
    bit PPUSTATUS
    bpl @v1
    txa
@clr:
    sta $00,x
    sta $0100,x
    sta $0200,x                 ; hide_sprites only writes Y, DMA reads all four bytes
    sta $0300,x
    sta $0400,x
    sta $0500,x
    sta $0600,x
    sta $0700,x
    inx
    bne @clr
    jsr hide_sprites
@v2:
    bit PPUSTATUS
    bpl @v2
    lda #$0F
    sta $4015
.if .defined(MAPPER_30) .or .defined(MAPPER_2)
    jsr upload_chr_ram
.elseif .defined(MAPPER_4)
    jsr mmc3_init
    jsr sram_load
.endif
    jsr silence_apu
    lda #0
    jsr load_level_palette
    lda #$88
    sta ctrl_sh
    jsr goto_title

main_loop:
    jsr read_pads_2p
    lda state
    cmp #ST_PLAY
    bne @not_play
    lda pad_new
    and #PAD_START
    beq @run_play
    lda #ST_PAUSE
    sta state
    jsr silence_apu
    jmp @done
@run_play:
    jsr play_frame
    jsr check_win_score
    jmp @done
@not_play:
    cmp #ST_KO
    bne @not_ko
    jsr ko_frame
    jmp @done
@not_ko:
    cmp #ST_FINISH
    bne @not_fin
    jsr finish_frame
    jmp @done
@not_fin:
    cmp #ST_PAUSE
    bne @not_pause
    lda pad_new
    and #PAD_START
    bne @unp
    jmp @done
@unp:
    lda #ST_PLAY
    sta state
    jmp @done
@not_pause:
    cmp #ST_CUTSCENE
    bne @not_cut
    jsr cutscene_tick
    jmp @done
@not_cut:
    cmp #ST_TITLE
    bne @not_title
    lda pad_new
    and #PAD_SELECT
    beq @tspr
    lda two_player
    eor #1
    sta two_player
@tspr:
.ifdef MAPPER_4
    jsr sram_continue_pressed
    bcc @draw_title
    jsr resume_checkpoint
    jmp @done
@draw_title:
.endif
    jsr draw_title_sprite
    jmp @wait_start
@not_title:
    cmp #ST_END
    bne @wait_start
    jsr draw_title_sprite
@wait_start:
    lda pad_new
    and #PAD_START
    beq @done
    jsr start_pressed
@done:
    jsr update_audio
    jsr wait_frame
    jmp main_loop

.if .defined(MAPPER_30) .or .defined(MAPPER_2)
switch_bank:
    tax
    sta BANK_TABLE,x
    rts

upload_chr_ram:
    lda #0
    jsr switch_bank
    lda PPUSTATUS
    lda #$00
    sta PPUADDR
    sta PPUADDR
    lda #<CHR_DATA
    sta ptr
    lda #>CHR_DATA
    sta ptr+1
    ldx #32
    ldy #0
@cp:
    lda (ptr),y
    sta PPUDATA
    iny
    bne @cp
    inc ptr+1
    dex
    bne @cp
    rts
.endif

nmi:
    pha
    txa
    pha
    tya
    pha
    lda frame_done
    beq @ok
    inc lag_count
@ok:
    lda #0
    sta OAMADDR
    lda #>oam
    sta OAMDMA
    lda hud_dirty
    beq @no_hud
    jsr flush_hud
    lda #0
    sta hud_dirty
@no_hud:
    lda PPUSTATUS
    lda #0
    sta PPUSCROLL
    sta PPUSCROLL
    lda ctrl_sh
    sta PPUCTRL
    lda mask_sh
    sta PPUMASK
    inc frame
    lda #1
    sta frame_done
    pla
    tay
    pla
    tax
    pla
irq:
nmi_return:
    rti

wait_frame:
    lda #0
frame_wait_ready:
    sta frame_done
@w:
    lda frame_done
    beq @w
    rts

ppu_off:
    lda #0
    sta mask_sh
    sta PPUMASK
    lda ctrl_sh
    and #$7F
    sta PPUCTRL
    rts

ppu_on:
    lda #$1E
    sta mask_sh
    lda ctrl_sh
    sta PPUCTRL
    jsr wait_frame
    rts

hide_sprites:
    lda #$FF
    ldx #0
@h:
    sta oam,x
    inx
    inx
    inx
    inx
    bne @h
    rts

load_level_palette:
    tax
    lda LVL_PAL_LO,x
    sta pal_ptr
    lda LVL_PAL_HI,x
    sta pal_ptr+1
    lda PPUSTATUS
    lda #$3F
    sta PPUADDR
    lda #$00
    sta PPUADDR
    ldy #0
@p:
    lda (pal_ptr),y
    sta PPUDATA
    iny
    cpy #32
    bne @p
    rts

clear_nt:
    sta nmi_tmp
    lda PPUSTATUS
    lda #$20
    sta PPUADDR
    lda #$00
    sta PPUADDR
    ldy #4
    ldx #0
    lda #0
@c:
    sta PPUDATA
    inx
    bne @c
    dey
    bne @c
    lda #$23
    sta PPUADDR
    lda #$C0
    sta PPUADDR
    ldx #64
    lda nmi_tmp
@a:
    sta PPUDATA
    dex
    bne @a
    rts

print_center:
    sta tmp+2
    ldy #0
@len:
    lda (ptr),y
    beq @got
    iny
    bne @len
@got:
    sty tmp
    lda #32
    sec
    sbc tmp
    lsr
    sta tmp+3
    lda tmp+2
    lsr
    lsr
    lsr
    ora #$20
    sta tmp+1
    lda tmp+2
    asl
    asl
    asl
    asl
    asl
    ora tmp+3
    sta tmp
    lda PPUSTATUS
    lda tmp+1
    sta PPUADDR
    lda tmp
    sta PPUADDR
    ldy #0
@w:
    lda (ptr),y
    beq @done
    sta PPUDATA
    iny
    bne @w
@done:
    rts

; Zero-sprite BG nametable HUD: life bars, 99s BCD timer, round pips (rows 1..2)
flush_hud:
    lda PPUSTATUS
    lda #$20
    sta PPUADDR
    lda #$20
    sta PPUADDR
    ldx #0
@r1:
    lda hud_row1,x
    sta PPUDATA
    inx
    cpx #32
    bne @r1
    lda #$20
    sta PPUADDR
    lda #$40
    sta PPUADDR
    ldx #0
@r2:
    lda hud_row2,x
    sta PPUDATA
    inx
    cpx #32
    bne @r2
    rts

build_hud:
    ldx #0
    lda #$20
@clr:
    sta hud_row1,x
    sta hud_row2,x
    inx
    cpx #32
    bne @clr
    ; Row 1: "P1 " + 8-tile bar + " 99 " + 8-tile bar + " P2"
    lda #'P'
    sta hud_row1+1
    lda #'1'
    sta hud_row1+2
    lda f_hp
    jsr hp_to_bar               ; 0..8 tiles scaled to MAX_HP
    sta tmp
    ldx #0
@b1:
    lda #'-'
    cpx tmp
    bcs @b1e
    lda #'I'
@b1e:
    sta hud_row1+4,x
    inx
    cpx #8
    bne @b1
    ; 99s BCD timer at cols 15..16
    lda timer_bcd
    lsr
    lsr
    lsr
    lsr
    clc
    adc #$30
    sta hud_row1+15
    lda timer_bcd
    and #$0F
    clc
    adc #$30
    sta hud_row1+16
    ; P2 life bar at cols 20..27 (left-to-right)
    lda f_hp+1
    jsr hp_to_bar
    sta tmp
    ldx #0
@b2:
    lda #'-'
    cpx tmp
    bcs @b2e
    lda #'I'
@b2e:
    sta hud_row1+20,x
    inx
    cpx #8
    bne @b2
    lda #'P'
    sta hud_row1+29
    lda #'2'
    sta hud_row1+30
    ; Row 2: round win pips & round indicator ("R1")
    ldx f_wins
    beq @w2
    lda #'O'
    sta hud_row2+4
    cpx #2
    bcc @w2
    sta hud_row2+6
.if ROUND_WINS = 3
    cpx #3
    bcc @w2
    sta hud_row2+8
.endif
@w2:
    ldx f_wins+1
    beq @rnd
    lda #'O'
    sta hud_row2+26
    cpx #2
    bcc @rnd
    sta hud_row2+24
.if ROUND_WINS = 3
    cpx #3
    bcc @rnd
    sta hud_row2+22
.endif
@rnd:
    lda #'R'
    sta hud_row2+15
    lda fight_round
    clc
    adc #$30
    sta hud_row2+16
    lda #1
    sta hud_dirty
    rts

; Scale A (0..MAX_HP, where MAX_HP is 8..24) into 0..8 HUD bar tiles.
; Clobbers A, X; preserves Y and zero-page temps.
hp_to_bar:
    cmp #0
    beq @hb_ret
    cmp #MAX_HP
    bcc @hb_scale
    lda #8
    rts
@hb_scale:
    asl
    asl
    asl
    ldx #0
@hb_div:
    cmp #MAX_HP
    bcc @hb_done
    sec
    sbc #MAX_HP
    inx
    bne @hb_div
@hb_done:
    txa
    bne @hb_ret
    lda #1
@hb_ret:
    rts

; ---------------------------------------------------------------- screens
goto_title:
    jsr ppu_off
    lda #0
    jsr load_level_palette
    lda #$FF
    jsr clear_nt
    jsr draw_title_art
    lda #<TITLE_STR
    sta ptr
    lda #>TITLE_STR
    sta ptr+1
    lda #7
    jsr print_center
    lda STORY_STR
    beq @ns
    lda #<STORY_STR
    sta ptr
    lda #>STORY_STR
    sta ptr+1
    lda #10
    jsr print_center
@ns:
    lda #<STR_1P
    sta ptr
    lda #>STR_1P
    sta ptr+1
    lda #16
    jsr print_center
    lda #<STR_2P
    sta ptr
    lda #>STR_2P
    sta ptr+1
    lda #18
    jsr print_center
    lda #<STR_PRESS
    sta ptr
    lda #>STR_PRESS
    sta ptr+1
    lda #22
    jsr print_center
    lda #0
    sta cur_song
    sta mus_idx
.ifdef MAPPER_4
    jsr sram_draw_continue
.endif
    lda #ST_TITLE
    sta state
    jsr screen_common
    jmp draw_title_sprite

draw_title_sprite:
    jsr hide_sprites
    lda #0
    sta oam_i
    lda #<META_F_IDLE
    sta meta_ptr
    lda #>META_F_IDLE
    sta meta_ptr+1
    lda #120
    sta meta_x
    lda #92
    sta meta_y
    lda #0
    sta meta_flip
    sta meta_pal
    lda #16
    sta meta_w
    jsr draw_metasprite
    lda state
    cmp #ST_TITLE
    bne @done
    ldy oam_i
    lda #127
    ldx two_player
    beq @c1
    lda #143
@c1:
    sta oam,y
    lda #SPR_CURSOR
    sta oam+1,y
    lda #2
    sta oam+2,y
    lda #84
    sta oam+3,y
@done:
    rts

show_message:
    jsr ppu_off
    lda #$FF
    jsr clear_nt
    lda msg_ptr
    sta ptr
    lda msg_ptr+1
    sta ptr+1
    lda #11
    jsr print_center
    lda #<STR_PRESS
    sta ptr
    lda #>STR_PRESS
    sta ptr+1
    lda #18
    jsr print_center
    lda #ST_MSG
    sta state
    jmp screen_common

show_ending:
    jsr ppu_off
.ifdef MAPPER_4
    jsr sram_save
.endif
    lda #$FF
    jsr clear_nt
    jsr draw_ending_art
    lda #<STR_CONGRATS
    sta ptr
    lda #>STR_CONGRATS
    sta ptr+1
    lda #7
    jsr print_center
    jsr select_ending_ptr
    lda #10
    jsr print_center
    lda #<STR_CREDITS
    sta ptr
    lda #>STR_CREDITS
    sta ptr+1
    lda #18
    jsr print_center
    lda #<STR_PRESS
    sta ptr
    lda #>STR_PRESS
    sta ptr+1
    lda #20
    jsr print_center
    lda #0
    sta next_state
    lda #ST_END
    sta state
    jsr screen_common
    jmp draw_title_sprite

screen_common:
    lda #0
    sta cam_lo
    sta cam_hi
    sta hud_dirty
    jsr hide_sprites
    jmp ppu_on

.ifdef MAPPER_4
; Restore the saved stage and flags, then initialise a fresh attempt.
resume_checkpoint:
    lda #0
    sta fight_hits
    jmp start_level
.endif

start_pressed:
    lda state
    cmp #ST_TITLE
    beq @new_g
    cmp #ST_END
    beq @title
    lda next_state
    cmp #1
    beq @go_lvl
@title:
    jmp goto_title
@new_g:
    lda #0
    sta level
    sta score
    sta score+1
    sta score+2
    sta score+3
    sta fight_hits
    jsr clear_story_flags
    jsr try_start_intro_cutscene
    bcc @go_lvl
    rts
@go_lvl:
    jmp start_level

; ---------------------------------------------------------------- match / round init
start_level:
.ifdef MAPPER_4
    jsr ppu_off
    jsr sram_save
.endif
    lda #0
    sta f_wins
    sta f_wins+1
    lda #1
    sta fight_round
start_round:
    jsr ppu_off
    lda level
    jsr load_level_palette
.if .defined(MAPPER_30) .or .defined(MAPPER_2)
    ldx level
    lda LVL_BANK,x
    jsr switch_bank
.elseif .defined(MAPPER_4)
    ldx level
    lda LVL_BANK,x
    jsr mmc3_switch_prg
.endif
    ldx level
    lda LVL_DATA_LO,x
    sta ptr
    lda LVL_DATA_HI,x
    sta ptr+1
    lda #<level_ram
    sta msg_ptr
    lda #>level_ram
    sta msg_ptr+1
    ldx #4
    ldy #0
@cp:
    lda (ptr),y
    sta (msg_ptr),y
    iny
    bne @cp
    inc ptr+1
    inc msg_ptr+1
    dex
    bne @cp
    ; Position fighters
    lda #64
    sta f_x
    sta px_lo
    lda #176
    sta f_x+1
    lda #FLOOR_Y
    sta f_y
    sta f_y+1
    sta py
    lda #0
    sta px_hi
    sta cam_lo
    sta cam_hi
    sta f_vy
    sta f_vy+1
    sta f_facing
    sta f_act
    sta f_act+1
    sta f_move
    sta f_move+1
    sta f_mframe
    sta f_mframe+1
    sta f_mhit
    sta f_mhit+1
    sta f_stun
    sta f_stun+1
    sta fb_alive
    sta fb_alive+1
    sta spark_t
    sta hitstop
    lda #1
    sta f_facing+1
    lda #MAX_HP
    sta f_hp
    sta f_hp+1
    sta fight_hp1
    sta fight_hp2
    lda #ROUND_TIME_BCD
    sta timer_bcd
    lda #60
    sta timer_sub
    lda #45
    sta ai_cd
    ; Clear input ring buffers
    ldx #7
    lda #0
@ci:
    sta inp_buf_p1,x
    sta inp_buf_p2,x
    dex
    bpl @ci
.ifdef STAGE_SONGS
    ldx level
    lda LVL_SONG,x
.else
    lda level
    and #$01
.endif
    sta cur_song
    lda #0
    sta mus_idx
    jsr draw_arena
    jsr build_hud
    jsr flush_hud
    lda #0
    sta hud_dirty
    lda #ST_PLAY
    sta state
    jsr draw_sprites
    jmp ppu_on

get_mt:
    stx tmp+1
    asl
    asl
    asl
    sta tmp
    tya
    lsr
    clc
    adc tmp
    tax
    lda level_ram,x
    ldx tmp+1
    sta tmp
    tya
    and #1
    beq @lo
    lda tmp
    lsr
    lsr
    lsr
    lsr
    rts
@lo:
    lda tmp
    and #$0F
    rts

draw_arena:
    lda #0
    jsr clear_nt
    ldx #0
@col:
    stx tmp+2
    ldy #2
@row:
    sty tmp+3
    lda tmp+2
    jsr get_mt
    tax
    lda tmp+3
    lsr
    lsr
    ora #$20
    sta tmp+1
    lda tmp+3
    asl
    asl
    asl
    asl
    asl
    asl
    sta tmp
    lda tmp+2
    asl
    ora tmp
    sta tmp
    lda PPUSTATUS
    lda tmp+1
    sta PPUADDR
    lda tmp
    sta PPUADDR
    lda MT_TL,x
    sta PPUDATA
    lda MT_TR,x
    sta PPUDATA
    lda tmp
    clc
    adc #32
    sta tmp
    bcc @nh
    inc tmp+1
@nh:
    lda PPUSTATUS
    lda tmp+1
    sta PPUADDR
    lda tmp
    sta PPUADDR
    lda MT_BL,x
    sta PPUDATA
    lda MT_BR,x
    sta PPUDATA
    ldy tmp+3
    iny
    cpy #15
    bne @row
    ldx tmp+2
    inx
    cpx #16
    bne @col
    ; HUD attribute row 0 -> palette 3 (white text/bars), floor row 6..7 -> palette 0
    lda PPUSTATUS
    lda #$23
    sta PPUADDR
    lda #$C0
    sta PPUADDR
    ldx #8
    lda #$FF
@ah:
    sta PPUDATA
    dex
    bne @ah
    rts

; ---------------------------------------------------------------- combat loop
play_frame:
    ; Hitstop freeze on heavy impacts
    lda hitstop
    beq @no_hs
    dec hitstop
    jmp draw_sprites
@no_hs:
    ; Record inputs into 8-frame circular ring buffers
    ldx inp_head
    lda joy1_cur
    sta inp_buf_p1,x
    lda joy2_cur
    sta inp_buf_p2,x
    inx
    txa
    and #$07
    sta inp_head

    ; Update the configured BCD clock once per 60 active frames.
    dec timer_sub
    bne @no_sec
    lda #60
    sta timer_sub
    lda timer_bcd
    sec
    sbc #1
    sta tmp
    and #$0F
    cmp #$0A
    bcc @bcd_ok
    lda tmp
    sec
    sbc #6
    sta tmp
@bcd_ok:
    lda tmp
    sta timer_bcd
    bne @update_timer
    jmp trigger_ko              ; End on 01 -> 00. KO also refreshes the HUD.
@update_timer:
    jsr build_hud
@no_sec:
    ; Auto-face fighters when grounded and idle/walking
    jsr update_facing

    ; Update P1 (human)
    lda #0
    sta f_idx
    lda joy1_cur
    ldy joy1_new
    jsr update_fighter

    ; Update P2 (human if two_player!=0, else CPU ladder AI)
    lda #1
    sta f_idx
    lda two_player
    beq @cpu
    lda joy2_cur
    ldy joy2_new
    jsr update_fighter
    jmp @phys
@cpu:
    jsr update_cpu_ai
@phys:
    ; Pushbox separation so fighters cannot overlap horizontally
    jsr resolve_pushbox
    ; Active hitboxes & fireballs vs opponent hurtboxes
    jsr update_fireballs
    lda #0
    sta f_idx
    lda #1
    sta opp_idx
    jsr check_melee_hit
    lda #1
    sta f_idx
    lda #0
    sta opp_idx
    jsr check_melee_hit

    ; Spark VFX countdown
    lda spark_t
    beq @sync
    dec spark_t
@sync:
    ; Mirror P1 telemetry to standard validation symbols
    lda f_x
    sta px_lo
    lda f_y
    sta py
    lda f_hp
    sta fight_hp1
    lda f_hp+1
    sta fight_hp2
    ; Check K.O.
    lda f_hp
    beq @ko
    lda f_hp+1
    beq @ko
    jmp draw_sprites
@ko:
    jmp trigger_ko

update_facing:
    lda f_x
    cmp f_x+1
    bcs @p1_right
    lda #0
    sta f_facing
    lda #1
    sta f_facing+1
    rts
@p1_right:
    lda #1
    sta f_facing
    lda #0
    sta f_facing+1
    rts

; Input: f_idx = 0 or 1, A = cur pad, Y = new pad
update_fighter:
    sta tmp+2                   ; cur pad
    sty tmp+3                   ; new pad
    ldx f_idx
    ; Airborne jump gravity
    lda f_y,x
    cmp #FLOOR_Y
    bcc @air
    lda f_vy,x
    bmi @air
    jmp @grounded
@air:
    lda f_y,x
    clc
    adc f_vy,x
    cmp #FLOOR_Y
    bcc @air_ok
    lda #FLOOR_Y
    sta f_y,x
    lda #0
    sta f_vy,x
    lda f_act,x
    cmp #ACT_JUMP
    bne @air_done
    lda #ACT_IDLE
    sta f_act,x
    jmp @air_done
@air_ok:
    sta f_y,x
    lda frame
    and #$01
    bne @air_x
    inc f_vy,x
@air_x:
    ; Air horizontal drift
    lda tmp+2
    and #PAD_R
    beq @air_l
    jsr move_f_right
    jmp @air_done
@air_l:
    lda tmp+2
    and #PAD_L
    beq @air_done
    jsr move_f_left
@air_done:
    rts

@grounded:
    ; Stun lock (hitstun or blockstun)
    lda f_stun,x
    beq @not_stun
    dec f_stun,x
    bne @stun_hold
    lda #ACT_IDLE
    sta f_act,x
@stun_hold:
    rts
@not_stun:
    ; Active attack frame progression
    lda f_act,x
    cmp #ACT_ATTACK
    bne @free
    inc f_mframe,x
    ldy f_move,x
    ; Total frames = startup + active + recovery
    lda MV_TOTAL,y
    cmp f_mframe,x
    bne @atk_chk_fb
    lda #ACT_IDLE
    sta f_act,x
    rts
@atk_chk_fb:
    ; Fireball spawns on startup frame of move 3
    cpy #3
    bne @atk_ret
    lda f_mframe,x
    cmp MV_STARTUP+3
    bne @atk_ret
    jsr spawn_fireball
@atk_ret:
    rts

@free:
    ; Check attacks: Motion special (D, F + A from 8-frame ring buffer) or A+B -> move 3
    lda tmp+3
    and #PAD_A
    beq @chk_b
    jsr check_motion_special
    bcs @do_spec
    lda tmp+2
    and #PAD_B
    bne @do_spec
    ; Crouch sweep (DOWN + A) -> move 2
    lda tmp+2
    and #PAD_D
    bne @do_sweep
    ; Standing Heavy Kick (A) -> move 1
    lda #1
    jmp start_move
@do_spec:
    lda #3
    jmp start_move
@do_sweep:
    lda #2
    jmp start_move
@chk_b:
    lda tmp+3
    and #PAD_B
    beq @chk_jump
    ; Light Punch (B) -> move 0
    lda #0
    jmp start_move
@chk_jump:
    lda tmp+2
    and #PAD_U
    beq @chk_crouch
    lda #$FA                    ; -6 px/frame jump impulse
    sta f_vy,x
    lda #ACT_JUMP
    sta f_act,x
    rts
@chk_crouch:
    lda tmp+2
    and #PAD_D
    beq @chk_walk
    lda #ACT_CROUCH
    sta f_act,x
    rts
@chk_walk:
    lda tmp+2
    and #PAD_R
    beq @chk_wl
    jsr move_f_right
    lda #ACT_WALK
    sta f_act,x
    rts
@chk_wl:
    lda tmp+2
    and #PAD_L
    beq @idle
    jsr move_f_left
    lda #ACT_WALK
    sta f_act,x
    rts
@idle:
    lda #ACT_IDLE
    sta f_act,x
    rts

; Input: A = move id (0..3), X = f_idx
start_move:
    sta f_move,x
    lda #ACT_ATTACK
    sta f_act,x
    lda #0
    sta f_mframe,x
    sta f_mhit,x
    cpx #0
    bne @sfx
    inc fight_hits
@sfx:
    lda #SFX_SWING
    jsr play_sfx
    ldx f_idx
    rts

; Scan 8-frame circular input ring buffer for quarter-circle (DOWN -> FORWARD)
; Output: C=1 if motion found, C=0 otherwise. Preserves X.
check_motion_special:
    lda #0
    sta tmp                     ; saw_down flag
    ldy #0
@scan:
    lda f_idx
    bne @p2b
    lda inp_buf_p1,y
    jmp @gotb
@p2b:
    lda inp_buf_p2,y
@gotb:
    and #PAD_D
    beq @sn
    lda #1
    sta tmp
@sn:
    iny
    cpy #8
    bne @scan
    lda tmp
    beq @no
    ; Also require holding forward right now
    lda f_facing,x
    bne @need_l
    lda tmp+2
    and #PAD_R
    bne @yes
    jmp @no
@need_l:
    lda tmp+2
    and #PAD_L
    bne @yes
@no:
    clc
    rts
@yes:
    sec
    rts

move_f_right:
    lda f_x,x
    cmp #224
    bcs @done
    clc
    adc #2
    sta f_x,x
@done:
    rts

move_f_left:
    lda f_x,x
    cmp #18
    bcc @done
    sec
    sbc #2
    sta f_x,x
@done:
    rts

; Deterministic CPU ladder AI for Fighter 1
update_cpu_ai:
    lda #0
    sta tmp+2
    sta tmp+3
    lda ai_cd
    beq @think
    dec ai_cd
    jmp @run
@think:
    ; Compute abs distance between P1 and CPU
    lda f_x+1
    sec
    sbc f_x
    bpl @pos
    eor #$FF
    clc
    adc #1
@pos:
    cmp #30
    bcs @approach
    ; In melee range: punch or block depending on frame parity + stage level
    lda frame
    and #$03
    beq @ai_punch
    cmp #1
    beq @ai_kick
    ; Hold away (block)
    lda f_facing+1
    beq @blk_l
    lda #PAD_R
    jmp @set_blk
@blk_l:
    lda #PAD_L
@set_blk:
    sta tmp+2
    jmp @run
@ai_punch:
    lda #PAD_B
    sta tmp+3
    lda #AI_PUNCH_CD
    sta ai_cd
    jmp @run
@ai_kick:
    lda #PAD_A
    sta tmp+3
    lda #AI_KICK_CD
    sta ai_cd
    jmp @run
@approach:
    ; Walk toward P1
    lda f_x+1
    cmp f_x
    bcc @go_r
    lda #PAD_L
    sta tmp+2
    jmp @run
@go_r:
    lda #PAD_R
    sta tmp+2
@run:
    lda tmp+2
    sta ai_pad
    ldy tmp+3
    jmp update_fighter

; Pushbox: keep fighters at least 16 px apart horizontally
resolve_pushbox:
    lda f_x
    sec
    sbc f_x+1
    bpl @p1_gt
    ; P1 < P2: dist = f_x+1 - f_x
    eor #$FF
    clc
    adc #1
    cmp #16
    bcs @done
    lda f_x
    cmp #18
    bcc @push2r
    dec f_x
@push2r:
    lda f_x+1
    cmp #224
    bcs @done
    inc f_x+1
    rts
@p1_gt:
    cmp #16
    bcs @done
    lda f_x+1
    cmp #18
    bcc @push1r
    dec f_x+1
@push1r:
    lda f_x
    cmp #224
    bcs @done
    inc f_x
@done:
    rts

spawn_fireball:
    ldx f_idx
    lda fb_alive,x
    bne @done
    lda #1
    sta fb_alive,x
    lda f_facing,x
    sta fb_dir,x
    lda f_x,x
    clc
    adc #4
    sta fb_x,x
    lda f_y,x
    clc
    adc #20
    sta fb_y,x
    lda #SFX_FIRE
    jsr play_sfx
    ldx f_idx
@done:
    rts

update_fireballs:
    ldx #0
@fl:
    stx f_idx
    lda fb_alive,x
    beq @next
    lda fb_dir,x
    bne @go_l
    lda fb_x,x
    clc
    adc #3
    cmp #244
    bcs @kill
    sta fb_x,x
    jmp @chk_hit
@go_l:
    lda fb_x,x
    sec
    sbc #3
    cmp #8
    bcc @kill
    sta fb_x,x
@chk_hit:
    ; Fireball 8x8 hitbox vs opponent hurtbox
    lda fb_x,x
    sta hb_x
    lda fb_y,x
    sta hb_y
    lda #8
    sta hb_w
    sta hb_h
    txa
    eor #1
    sta opp_idx
    jsr load_hurtbox
    jsr aabb_overlap
    bcc @next
    ldx f_idx
    lda #0
    sta fb_alive,x
    lda #3                      ; move 3 damage/stun
    jsr apply_hit
    jmp @next
@kill:
    lda #0
    sta fb_alive,x
@next:
    ldx f_idx
    inx
    cpx #2
    bne @fl
    rts

; Check active melee hitbox for f_idx against opp_idx hurtbox
check_melee_hit:
    ldx f_idx
    lda f_act,x
    cmp #ACT_ATTACK
    bne @done
    lda f_mhit,x
    bne @done
    ldy f_move,x
    cpy #3                      ; move 3 uses fireball projectile
    beq @done
    lda f_mframe,x
    cmp MV_STARTUP,y
    bcc @done
    cmp MV_ACT_END,y
    bcs @done
    ; Build hitbox (hb_x, hb_y, hb_w, hb_h)
    lda MV_HW,y
    sta hb_w
    lda MV_HH,y
    sta hb_h
    lda f_y,x
    clc
    adc MV_HY_OFF,y
    sta hb_y
    lda f_facing,x
    bne @left_hb
    lda f_x,x
    clc
    adc MV_HX_OFF,y
    sta hb_x
    jmp @chk
@left_hb:
    lda f_x,x
    sec
    sbc MV_HW,y
    sta hb_x
@chk:
    jsr load_hurtbox
    jsr aabb_overlap
    bcc @done
    ldx f_idx
    lda #1
    sta f_mhit,x
    lda f_move,x
    jmp apply_hit
@done:
    rts

; Load hurtbox for opp_idx into (db_x, db_y, db_w, db_h)
load_hurtbox:
    ldx opp_idx
    lda f_x,x
    sta db_x
    lda #16
    sta db_w
    lda f_act,x
    cmp #ACT_CROUCH
    beq @cr
    lda f_y,x
    sta db_y
    lda #32
    sta db_h
    rts
@cr:
    lda f_y,x
    clc
    adc #12
    sta db_y
    lda #20
    sta db_h
    rts

; AABB overlap between hb_* and db_* -> C=1 if overlapping
aabb_overlap:
    lda hb_x
    clc
    adc hb_w
    cmp db_x
    bcc @no
    lda db_x
    clc
    adc db_w
    cmp hb_x
    bcc @no
    lda hb_y
    clc
    adc hb_h
    cmp db_y
    bcc @no
    lda db_y
    clc
    adc db_h
    cmp hb_y
    bcc @no
    sec
    rts
@no:
    clc
    rts

; Apply hit from move A (0..3) onto opp_idx
apply_hit:
    tay                         ; Y = move id
    ldx opp_idx
    ; Check if defender is holding back (blocking)
    lda f_idx
    beq @def_p2
    lda joy1_cur
    jmp @chk_blk
@def_p2:
    lda two_player
    beq @def_cpu
    lda joy2_cur
    jmp @chk_blk
@def_cpu:
    lda ai_pad
@chk_blk:
    sta tmp+3
    lda f_facing,x
    bne @blk_r
    lda tmp+3
    and #PAD_L
    bne @check_low
    jmp @no_blk
@blk_r:
    lda tmp+3
    and #PAD_R
    beq @no_blk
@check_low:
    ; Low attacks (MV_GUARD == 1) require crouching block (PAD_D)
    lda MV_GUARD,y
    cmp #1
    bne @blocked
    lda tmp+3
    and #PAD_D
    beq @no_blk
@blocked:
    lda #ACT_BLOCK
    sta f_act,x
    lda MV_BLKSTUN,y
    sta f_stun,x
    lda #SFX_BLOCK
    jsr play_sfx
    jsr apply_pushback
    rts
@no_blk:
    ; Full hit: subtract damage, set hitstun, hitstop, spark VFX, update HUD
    lda f_hp,x
    sec
    sbc MV_DAMAGE,y
    bcs @hp_ok
    lda #0
@hp_ok:
    sta f_hp,x
    lda #ACT_HIT
    sta f_act,x
    lda MV_HITSTUN,y
    sta f_stun,x
    lda #6
    sta hitstop
    lda f_x,x
    sta spark_x
    lda f_y,x
    clc
    adc #20
    sta spark_y
    lda #8
    sta spark_t
    jsr apply_pushback
    ldx f_idx
    bne @sfx_h
    ldx #2
    jsr add_score
@sfx_h:
.ifdef MAPPER_4
    lda #0
    jsr play_dmc
.endif
    lda #SFX_HIT
    jsr play_sfx
    jmp build_hud

apply_pushback:
    ldx opp_idx
    lda f_facing,x
    beq @push_l
    lda f_x,x
    clc
    adc #8
    cmp #224
    bcc @ok
    lda #224
    jmp @ok
@push_l:
    lda f_x,x
    sec
    sbc #8
    cmp #16
    bcs @ok
    lda #16
@ok:
    sta f_x,x
    rts

trigger_ko:
.ifdef MAPPER_4
    lda #2
    jsr play_dmc
.endif
    lda #SFX_KO
    jsr play_sfx
    lda #60
    sta state_t
    lda #ST_KO
    sta state
    ; Mark loser knocked down and award round win
    lda f_hp
    cmp f_hp+1
    bcc @p2_won
    lda #ACT_KO
    sta f_act+1
    inc f_wins
    jmp @done_ko
@p2_won:
    lda #ACT_KO
    sta f_act
    inc f_wins+1
@done_ko:
    jsr build_hud
    jmp draw_sprites

ko_frame:
    jsr draw_sprites
    dec state_t
    bne @wait
    ; Match victory check (first to ROUND_WINS)
    lda f_wins
    cmp #ROUND_WINS
    bcs @go_fin
    lda f_wins+1
    cmp #ROUND_WINS
    bcs @go_fin
    inc fight_round
    jmp start_round
@go_fin:
    lda #45
    sta state_t
    lda #ST_FINISH
    sta state
@wait:
    rts

finish_frame:
    jsr draw_sprites
    dec state_t
    bne @wait
    lda f_wins
    cmp #ROUND_WINS
    bcs @won_match
    ; Player lost match -> return to title
    jmp goto_title
@won_match:
    jmp reach_exit
@wait:
    rts

add_score:
    lda score,x
    clc
    adc #1
    sta score,x
    cmp #10
    bcc @ok
    lda #0
    sta score,x
    dex
    bpl add_score
@ok:
    ; Sync hiscore if score > hiscore
    ldx #0
@hchk:
    lda score,x
    cmp hiscore,x
    bcc @hd
    bne @hcp
    inx
    cpx #4
    bne @hchk
    rts
@hcp:
    ldx #0
@hl:
    lda score,x
    sta hiscore,x
    inx
    cpx #4
    bne @hl
@hd:
    rts

reach_exit:
    ldx #0
    jsr add_score
    inc level
    jsr try_start_cutscene
    bcc @no_cut
    rts
@no_cut:
    lda level
    cmp #NUM_LEVELS
    bcs @win
    lda #<STR_CLEAR
    sta msg_ptr
    lda #>STR_CLEAR
    sta msg_ptr+1
    lda #1
    sta next_state
    jmp show_message
@win:
    jmp show_ending

; ---------------------------------------------------------------- OAM rendering (16x32 variable metasprites)
draw_sprites:
    jsr hide_sprites
.ifdef MAPPER_4
    ; Dynamic 1 KB CHR-ROM bank swap (R4 -> bank 13 upgrades P1 $84..$87 on attack, P2 $88..$8F stays intact)
    lda #6
    ldx f_act
    cpx #ACT_ATTACK
    bne @chr_set
    lda #13
@chr_set:
    jsr mmc3_chr_spr_lo
.endif
    lda #0
    sta oam_i
    ; Rotate P1/P2 draw order every frame (ent_rot)
    inc ent_rot
    lda ent_rot
    and #$01
    sta f_idx
    ldy #2
@fl:
    tya
    pha
    ldx f_idx
    lda f_x,x
    sta meta_x
    lda f_y,x
    sta meta_y
    txa                         ; palette 0 = P1, palette 1 = P2/CPU
    sta meta_pal
    lda #16
    sta meta_w
    lda #0
    ldy f_facing,x
    beq @nf
    lda #$40
@nf:
    sta meta_flip
    ; Select pose index 0..4 (0=idle, 1=punch, 2=kick, 3=crouch, 4=ko), +5 for P2 ($88..$8F enemy tiles)
    lda #0
    ldy f_act,x
    cpy #ACT_ATTACK
    bne @not_atk
    lda #1
    ldy f_move,x
    cpy #1
    bne @pose_idx
    lda #2
    jmp @pose_idx
@not_atk:
    cpy #ACT_CROUCH
    bne @not_cr
    lda #3
    jmp @pose_idx
@not_cr:
    cpy #ACT_KO
    bne @pose_idx
    lda #4
@pose_idx:
    cpx #0
    beq @p1_pose
    clc
    adc #5
@p1_pose:
    tay
    lda META_POSE_LO,y
    sta meta_ptr
    lda META_POSE_HI,y
    sta meta_ptr+1
@draw_f:
    jsr draw_metasprite
    lda f_idx
    eor #1
    sta f_idx
    pla
    tay
    dey
    bne @fl

    ; Draw active fireballs (1 sprite each)
    ldx #0
@fbl:
    lda fb_alive,x
    beq @fbn
    ldy oam_i
    lda fb_y,x
    sec
    sbc #1
    sta oam,y
    lda #SPR_FIRE_P
    cpx #0
    beq @fbt
    lda #SPR_FIRE_E
@fbt:
    sta oam+1,y
    lda #2
    sta oam+2,y
    lda fb_x,x
    sta oam+3,y
    tya
    clc
    adc #4
    sta oam_i
@fbn:
    inx
    cpx #2
    bne @fbl

    ; Draw hit spark VFX
    lda spark_t
    beq @done
    ldy oam_i
    lda spark_y
    sec
    sbc #1
    sta oam,y
    lda #SPR_SPARK
    sta oam+1,y
    lda #2
    sta oam+2,y
    lda spark_x
    sta oam+3,y
@done:
    rts

; ---------------------------------------------------------------- APU audio driver
silence_apu:
    lda #$30
    sta $4000
    sta $4004
    sta $400C
    lda #0
    sta $4008
    rts

play_sfx:
    sta sfx_t
    asl
    asl
    clc
    adc sfx_t
    tax
    lda SFX_TABLE,x
    tay
    lda #8
    cpy #$00
    bne @ch_p2
    sta sfx_p1_t
    jmp @ch_w
@ch_p2:
    cpy #$04
    bne @ch_n
    sta sfx_p2_t
    jmp @ch_w
@ch_n:
    sta sfx_noise_t
@ch_w:
    lda SFX_TABLE+1,x
    sta $4000,y
    lda SFX_TABLE+2,x
    sta $4001,y
    lda SFX_TABLE+3,x
    sta $4002,y
    lda SFX_TABLE+4,x
    sta $4003,y
    rts

update_audio:
    lda sfx_p1_t
    beq @d2
    dec sfx_p1_t
@d2:
    lda sfx_p2_t
    beq @d3
    dec sfx_p2_t
@d3:
    lda sfx_noise_t
    beq @chk_st
    dec sfx_noise_t
@chk_st:
    lda state
    cmp #ST_PLAY
    beq @tick
    cmp #ST_CUTSCENE
    beq @tick
    rts
@tick:
    lda mus_t
    beq @step
    dec mus_t
    rts
@step:
    ldx cur_song
    lda SONG_TEMPO,x
    sta mus_t
    lda sfx_p1_t
    bne @harm
    lda SONG_LEAD_LO,x
    sta mus_ptr
    lda SONG_LEAD_HI,x
    sta mus_ptr+1
    ldy mus_idx
    lda (mus_ptr),y
    beq @harm
    tay
    lda #$96
    sta $4000
    lda #$08
    sta $4001
    lda NOTE_LO,y
    sta $4002
    lda NOTE_HI,y
    ora #$08
    sta $4003
@harm:
    lda sfx_p2_t
    bne @bass
    ldx cur_song
    lda SONG_HARM_LO,x
    sta mus_ptr
    lda SONG_HARM_HI,x
    sta mus_ptr+1
    ldy mus_idx
    lda (mus_ptr),y
    beq @bass
    tay
    lda #$53
    sta $4004
    lda #$08
    sta $4005
    lda NOTE_LO,y
    sta $4006
    lda NOTE_HI,y
    ora #$08
    sta $4007
@bass:
    ldx cur_song
    lda SONG_BASS_LO,x
    sta mus_ptr
    lda SONG_BASS_HI,x
    sta mus_ptr+1
    ldy mus_idx
    lda (mus_ptr),y
    beq @drum
    tay
    lda #$C0
    sta $4008
    lda NOTE_LO,y
    sta $400A
    lda NOTE_HI,y
    ora #$08
    sta $400B
@drum:
    lda sfx_noise_t
    bne @adv
    ldx cur_song
    lda SONG_DRUM_LO,x
    sta mus_ptr
    lda SONG_DRUM_HI,x
    sta mus_ptr+1
    ldy mus_idx
    lda (mus_ptr),y
    beq @adv
    lda #$15
    sta $400C
    lda #$04
    sta $400E
    lda #$08
    sta $400F
@adv:
    inc mus_idx
    lda mus_idx
    and #$3F
    sta mus_idx
    rts

.include "stage_a_common.inc"
.include "story_runtime.inc"
.include "mmc3_runtime.inc"

.segment "RODATA"
STR_PRESS:    .byte "PRESS START", 0
STR_CLEAR:    .byte "MATCH WON!", 0
STR_1P:       .byte "1P ARCADE", 0
STR_2P:       .byte "2P VERSUS", 0
STR_CONGRATS: .byte "TOURNAMENT CHAMPION!", 0
STR_CREDITS:  .byte "MADE WITH MAKENES", 0

; ROM Frame-Data Combat Tables (moves: 0=Light Punch, 1=Heavy Kick, 2=Sweep, 3=Fireball)
MV_STARTUP:  .byte  3,  6,  5,  6
MV_ACT_END:  .byte  7, 11, 10, 10
MV_TOTAL:    .byte 13, 21, 21, 22
MV_DAMAGE:   .byte  2,  3,  3,  3
MV_HITSTUN:  .byte 10, 16, 18, 14
MV_BLKSTUN:  .byte  6, 10, 10,  8
MV_GUARD:    .byte  0,  0,  1,  0   ; 0=mid, 1=low
MV_HX_OFF:   .byte 14, 14, 14, 16
MV_HY_OFF:   .byte  6, 14, 22,  8
MV_HW:       .byte 12, 14, 16,  8
MV_HH:       .byte  8, 10,  8,  8

; Compact fighter variable metasprite tables: (dx, dy, tile, attr), terminated by $80
; Grounded on arena floor (FLOOR_Y + 32 = 208) with <= 3 sprites/scanline per fighter.
META_F_IDLE:
    .byte 0, 16, $80, 0
    .byte 8, 16, $81, 0
    .byte 0, 24, $82, 0
    .byte 8, 24, $83, 0
    .byte $80

META_F_PUNCH:
    .byte 0, 16, $84, 0
    .byte 8, 16, $85, 0
    .byte 16,18, $A8, 0
    .byte 0, 24, $86, 0
    .byte 8, 24, $87, 0
    .byte $80

META_F_KICK:
    .byte 0, 16, $84, 0
    .byte 8, 16, $85, 0
    .byte 0, 24, $86, 0
    .byte 8, 24, $87, 0
    .byte 16,24, $A8, 0
    .byte $80

META_F_CROUCH:
    .byte 0, 19, $80, 0
    .byte 8, 19, $81, 0
    .byte 0, 25, $82, 0
    .byte 8, 25, $83, 0
    .byte $80

META_F_KO:
    .byte 0, 24, $80, $80
    .byte 8, 24, $82, $80
    .byte 16,24, $83, $80
    .byte $80

; P2 / CPU Rival metasprites using enemy.png tile sheet ($88..$8F)
META_P2_IDLE:
    .byte 0, 16, $88, 0
    .byte 8, 16, $89, 0
    .byte 0, 24, $8A, 0
    .byte 8, 24, $8B, 0
    .byte $80

META_P2_PUNCH:
    .byte 0, 16, $8C, 0
    .byte 8, 16, $8D, 0
    .byte 16,18, $A8, 0
    .byte 0, 24, $8E, 0
    .byte 8, 24, $8F, 0
    .byte $80

META_P2_KICK:
    .byte 0, 16, $8C, 0
    .byte 8, 16, $8D, 0
    .byte 0, 24, $8E, 0
    .byte 8, 24, $8F, 0
    .byte 16,24, $A8, 0
    .byte $80

META_P2_CROUCH:
    .byte 0, 19, $88, 0
    .byte 8, 19, $89, 0
    .byte 0, 25, $8A, 0
    .byte 8, 25, $8B, 0
    .byte $80

META_P2_KO:
    .byte 0, 24, $88, $80
    .byte 8, 24, $8A, $80
    .byte 16,24, $8B, $80
    .byte $80

META_POSE_LO:
    .byte <META_F_IDLE, <META_F_PUNCH, <META_F_KICK, <META_F_CROUCH, <META_F_KO
    .byte <META_P2_IDLE, <META_P2_PUNCH, <META_P2_KICK, <META_P2_CROUCH, <META_P2_KO
META_POSE_HI:
    .byte >META_F_IDLE, >META_F_PUNCH, >META_F_KICK, >META_F_CROUCH, >META_F_KO
    .byte >META_P2_IDLE, >META_P2_PUNCH, >META_P2_KICK, >META_P2_CROUCH, >META_P2_KO

SFX_TABLE:
    .byte $0C, $1F, $00, $03, $10   ; swing
    .byte $0C, $1F, $00, $08, $18   ; hit impact
    .byte $04, $96, $88, $50, $10   ; block clink
    .byte $04, $9A, $8A, $70, $18   ; fireball
    .byte $00, $9F, $B2, $40, $B0   ; K.O.

.if .defined(MAPPER_30) .or .defined(MAPPER_2)
BANK_TABLE:
    .byte 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15
    .byte 16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31
.endif

.include "data.inc"

.segment "VECTORS"
    .addr nmi, reset, irq

.if .defined(MAPPER_30) .or .defined(MAPPER_2)
.segment "CHRDATA"
CHR_DATA:
    .incbin "chr.bin"
.else
.segment "CHARS"
    .incbin "chr.bin"
.endif

