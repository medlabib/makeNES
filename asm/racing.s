; makeNES top-down racing engine (NROM, UNROM 512 / mapper 30, or MMC3 / mapper 4, ca65)
; Simultaneous 2P (JOY1/JOY2) or 1P vs CPU AI, Sprite 0 split HUD,
; variable metasprite renderer + OAM rotation, 16-angle COS_16/SIN_16 physics,
; 6 surface classes (asphalt/grass/wall/boost/oil/finish), ordered waypoints,
; 3-lap races, story/cutscene/multi-ending support, and 3-song 4-channel APU music.

.include "config.inc"           ; MIRRORING, NUM_LEVELS, optionally PRG_BANKS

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
ST_MSG      = 3
ST_PAUSE    = 4
ST_END      = 5
ST_CUTSCENE = 6

NUM_CARS    = 2

SPR_CURSOR  = $AF
SPR_HUD_S0  = $2D

SFX_BOOST   = 0
SFX_LAP     = 1
SFX_OIL     = 2
SFX_BUMP    = 3
SFX_WIN     = 4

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
race_lap:      .res 1
race_spd:      .res 1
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
fade_level:    .res 1
fade_dirty:    .res 1
fade_t:        .res 1
hud_dirty:     .res 1
score:         .res 4
hiscore:       .res 4

.segment "OAM"
oam: .res 256

.segment "BSS"
car_x:       .res NUM_CARS
car_xsub:    .res NUM_CARS
car_y:       .res NUM_CARS
car_ysub:    .res NUM_CARS
car_ang:     .res NUM_CARS      ; 0..15 (0=E, 4=S, 8=W, 12=N)
car_spd:     .res NUM_CARS      ; 0..56
car_steer:   .res NUM_CARS      ; steer cooldown
car_boost:   .res NUM_CARS
car_spin:    .res NUM_CARS
car_oil_cd:  .res NUM_CARS      ; oil-slick re-trigger immunity frames
car_wp:      .res NUM_CARS      ; 0..4 ordered checkpoint
car_lap:     .res NUM_CARS      ; 1..=TOTAL_LAPS
car_old_x:   .res NUM_CARS
car_old_y:   .res NUM_CARS
car_idx:     .res 1
step_cnt:    .res 1
hud_buf:     .res 32
mtA:         .res 16
mtB:         .res 16
str_buf:     .res 16
story_flags: .res 8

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
    lda #0
    sta s0_active
    jsr silence_apu
    jmp @done
@run_play:
    jsr play_frame
    jsr check_win_score
    jmp @done
@not_play:
    cmp #ST_PAUSE
    bne @not_pause
    lda pad_new
    and #PAD_START
    beq @done
    lda #ST_PLAY
    sta state
    lda #1
    sta s0_active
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
    jsr wait_sprite0_split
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
    jsr flush_hud_row
    lda #0
    sta hud_dirty
@no_hud:
    ; Top band (rows 0..2 HUD or full screen) always scrolls at (0, 0)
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
    sta s0_active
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

; Print null-terminated string at (ptr) centered on nametable 0 row A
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

flush_hud_row:
    lda PPUSTATUS
    lda #$20
    sta PPUADDR
    lda #$20
    sta PPUADDR
    ldx #0
@fl:
    lda hud_buf,x
    sta PPUDATA
    inx
    cpx #32
    bne @fl
    rts

build_hud_buf:
    ldx #0
    lda #$20
@clr:
    sta hud_buf,x
    inx
    cpx #32
    bne @clr
    ; "P1 Lx-3 Sxx  P2 Lx-3  STx" starting at col 2
    lda #'P'
    sta hud_buf+2
    lda #'1'
    sta hud_buf+3
    lda #'L'
    sta hud_buf+5
    lda car_lap
    clc
    adc #$30
    sta hud_buf+6
    lda #'-'
    sta hud_buf+7
    lda #('0' + TOTAL_LAPS)
    sta hud_buf+8
    ; Speed readout (tens + ones of car_spd)
    lda #'S'
    sta hud_buf+10
    lda car_spd
    ldx #0
@div10:
    cmp #10
    bcc @d_done
    sec
    sbc #10
    inx
    jmp @div10
@d_done:
    clc
    adc #$30
    sta hud_buf+12
    txa
    clc
    adc #$30
    sta hud_buf+11
    ; P2 lap
    lda #'P'
    sta hud_buf+15
    lda #'2'
    sta hud_buf+16
    lda #'L'
    sta hud_buf+18
    lda car_lap+1
    clc
    adc #$30
    sta hud_buf+19
    lda #'-'
    sta hud_buf+20
    lda #('0' + TOTAL_LAPS)
    sta hud_buf+21
    ; Stage number
    lda #'S'
    sta hud_buf+25
    lda #'T'
    sta hud_buf+26
    lda level
    clc
    adc #$31
    sta hud_buf+27
    lda #1
    sta hud_dirty
    rts

; ---------------------------------------------------------------- title / screens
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
    lda #8
    jsr print_center
    lda STORY_STR
    beq @no_st
    lda #<STORY_STR
    sta ptr
    lda #>STORY_STR
    sta ptr+1
    lda #11
    jsr print_center
@no_st:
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
    sta jingle_mode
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
    lda #<META_CAR_H
    sta meta_ptr
    lda #>META_CAR_H
    sta meta_ptr+1
    lda #120
    sta meta_x
    lda #108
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
    sta play_cam_lo
    sta play_scroll_y
    sta play_nt_bit
    sta s0_active
    sta hud_dirty
    jsr hide_sprites
    jmp ppu_on

.ifdef MAPPER_4
; Restore the saved stage and flags, then initialise a fresh attempt.
resume_checkpoint:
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
    jsr clear_story_flags
    jsr try_start_intro_cutscene
    bcc @go_lvl
    rts
@go_lvl:
    jmp start_level

; ---------------------------------------------------------------- level load & track render
start_level:
    jsr ppu_off
.ifdef MAPPER_4
    jsr sram_save
.endif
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
    ; Initialize cars
    ldx level
    lda LVL_START_COL,x
    asl
    asl
    asl
    asl
    sta car_x
    sta car_x+1
    sta px_lo
    lda LVL_START_ROW,x
    asl
    asl
    asl
    asl
    sta car_y
    sta py
    sec
    sbc #16
    sta car_y+1
    lda #0
    sta px_hi
    sta cam_lo
    sta cam_hi
    sta play_cam_lo
    sta play_scroll_y
    sta play_nt_bit
    sta car_xsub
    sta car_xsub+1
    sta car_ysub
    sta car_ysub+1
    sta car_ang
    sta car_ang+1
    sta car_spd
    sta car_spd+1
    sta car_steer
    sta car_steer+1
    sta car_boost
    sta car_boost+1
    sta car_spin
    sta car_spin+1
    sta car_oil_cd
    sta car_oil_cd+1
    sta car_wp
    sta car_wp+1
    lda #1
    sta car_lap
    sta car_lap+1
    sta race_lap
    lda #0
    sta race_spd
    ; Alternate between songs 0 and 1 per track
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
    sta jingle_mode
    jsr draw_track
    jsr build_hud_buf
    jsr flush_hud_row
    lda #0
    sta hud_dirty
    lda #ST_PLAY
    sta state
    lda #1
    sta s0_active
    jsr draw_sprites
    jmp ppu_on

; Fetch metatile at col A (0..15), row Y (0..14) -> A (preserves X)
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

draw_track:
    lda #0
    jsr clear_nt
    ; Draw metatile rows 2..14 across cols 0..15 (rows 0..1 are HUD, row 2 top divider)
    ldx #0                      ; metatile col 0..15
@col:
    stx tmp+2
    ldy #2                      ; metatile row 2..14
@row:
    sty tmp+3
    lda tmp+2
    jsr get_mt
    tax
    ; Compute nametable address for top-left 8x8 tile of (col=tmp+2, row=tmp+3)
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
    ; Second tile row (+32)
    lda tmp
    clc
    adc #32
    sta tmp
    bcc @no_hi
    inc tmp+1
@no_hi:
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
    ; Write attribute table ($23C0..$23FF): row 0 of attrs ($23C0..$23C7) = $FF (BG3 white HUD)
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
    ; Remaining 56 attribute bytes computed from 2x2 metatile groups (arow 1..7, acol 0..7)
    ldy #1                      ; arow 1..7 (mt_row = arow*2)
@ar:
    sty tmp+3
    ldx #0                      ; acol 0..7 (mt_col = acol*2)
@ac:
    stx tmp+2
    ; BR: (c+1, r+1)
    lda tmp+3
    asl
    clc
    adc #1
    cmp #15
    bcs @br0
    tay
    lda tmp+2
    asl
    clc
    adc #1
    jsr get_mt
    tax
    lda MT_PAL,x
    jmp @br_ok
@br0:
    lda #0
@br_ok:
    asl
    asl
    sta nmi_tmp
    ; BL: (c, r+1)
    lda tmp+3
    asl
    clc
    adc #1
    cmp #15
    bcs @bl0
    tay
    lda tmp+2
    asl
    jsr get_mt
    tax
    lda MT_PAL,x
    jmp @bl_ok
@bl0:
    lda #0
@bl_ok:
    ora nmi_tmp
    asl
    asl
    sta nmi_tmp
    ; TR: (c+1, r)
    lda tmp+3
    asl
    tay
    lda tmp+2
    asl
    clc
    adc #1
    jsr get_mt
    tax
    lda MT_PAL,x
    ora nmi_tmp
    asl
    asl
    sta nmi_tmp
    ; TL: (c, r)
    lda tmp+3
    asl
    tay
    lda tmp+2
    asl
    jsr get_mt
    tax
    lda MT_PAL,x
    ora nmi_tmp
    sta PPUDATA
    ldx tmp+2
    inx
    cpx #8
    bne @ac
    ldy tmp+3
    iny
    cpy #8
    bne @ar
    ; Draw solid Sprite 0 HUD divider bar across nametable row 2 ($2040..$205F)
    lda PPUSTATUS
    lda #$20
    sta PPUADDR
    lda #$40
    sta PPUADDR
    ldx #32
    lda #SPR_HUD_S0
@div:
    sta PPUDATA
    dex
    bne @div
    rts

; ---------------------------------------------------------------- gameplay update
play_frame:
    ; Update Car 0 (P1)
    lda #0
    sta car_idx
    lda joy1_cur
    jsr update_car_human
    ; Update Car 1 (P2 if two_player!=0, else CPU waypoint AI)
    lda #1
    sta car_idx
    lda two_player
    beq @cpu
    lda joy2_cur
    jsr update_car_human
    jmp @after_cars
@cpu:
    jsr update_car_cpu
@after_cars:
    ; Mirror P1 telemetry to standard validation symbols
    lda car_x
    sta px_lo
    lda car_y
    sta py
    lda car_lap
    sta race_lap
    lda car_spd
    sta race_spd
    ; Refresh HUD every 8 frames
    lda frame
    and #$07
    bne @no_hud
    jsr build_hud_buf
@no_hud:
    jmp draw_sprites

; Input: A = controller bitmask, car_idx = 0 or 1
update_car_human:
    sta tmp+3                   ; save pad mask
    ldx car_idx
    ; Check oil spin-out timer
    lda car_spin,x
    beq @not_spin
    dec car_spin,x
    lda car_ang,x
    clc
    adc #1
    and #$0F
    sta car_ang,x
    lda car_spd,x
    beq @spin_go
    lda car_spd,x
    cmp #13
    bcc @spin_go
    dec car_spd,x
@spin_go:
    jmp @move_go
@not_spin:
    ; Steering with 4-frame repeat rate
    lda car_steer,x
    beq @can_steer
    dec car_steer,x
    jmp @gas
@can_steer:
    lda tmp+3
    and #PAD_R
    beq @chk_l
    lda car_ang,x
    clc
    adc #1
    and #$0F
    sta car_ang,x
    lda #4
    sta car_steer,x
    jmp @gas
@chk_l:
    lda tmp+3
    and #PAD_L
    beq @gas
    lda car_ang,x
    sec
    sbc #1
    and #$0F
    sta car_ang,x
    lda #4
    sta car_steer,x
@gas:
    lda tmp+3
    and #PAD_A
    beq @brake
    lda car_spd,x
    clc
    adc #2
    sta car_spd,x
    jmp @move_go
@brake:
    lda tmp+3
    and #PAD_B
    beq @coast
    lda car_spd,x
    cmp #3
    bcc @zero_spd
    sec
    sbc #3
    sta car_spd,x
    jmp @move_go
@coast:
    lda frame
    and #$01
    bne @move_go
    lda car_spd,x
    beq @move_go
    sec
    sbc #1
    sta car_spd,x
    jmp @move_go
@zero_spd:
    lda #0
    sta car_spd,x
@move_go:
    jmp step_car_physics

; Deterministic CPU AI steering toward ordered circuit waypoints
update_car_cpu:
    ldx car_idx
    lda car_spin,x
    beq @ai_ok
    dec car_spin,x
    lda car_ang,x
    clc
    adc #1
    and #$0F
    sta car_ang,x
    jmp step_car_physics
@ai_ok:
    ldy car_wp,x
    ; Compute target quadrant angle (0=E, 4=S, 8=W, 12=N)
    lda WP_ANG,y
    sta tmp+2
    lda car_steer,x
    beq @ai_turn
    dec car_steer,x
    jmp @ai_gas
@ai_turn:
    lda tmp+2
    sec
    sbc car_ang,x
    and #$0F
    beq @ai_gas
    cmp #8
    bcs @ai_left
    lda car_ang,x
    clc
    adc #1
    and #$0F
    sta car_ang,x
    jmp @ai_cd
@ai_left:
    lda car_ang,x
    sec
    sbc #1
    and #$0F
    sta car_ang,x
@ai_cd:
    lda #4
    sta car_steer,x
@ai_gas:
    lda car_spd,x
    cmp #26
    bcs @ai_move
    inc car_spd,x
@ai_move:
    jmp step_car_physics

; Apply surface physics, 16-angle movement, wall bounce, and ordered lap waypoints for car_idx
step_car_physics:
    ldx car_idx
    ; Save previous position for wall bounce recovery
    lda car_x,x
    sta car_old_x,x
    lda car_y,x
    sta car_old_y,x
    ; Sample surface tile under car center (x+8, y+8)
    lda car_y,x
    clc
    adc #8
    lsr
    lsr
    lsr
    lsr
    tay
    lda car_x,x
    clc
    adc #8
    lsr
    lsr
    lsr
    lsr
    jsr get_mt
    tay
    lda MT_COL,y
    sta tmp+3                   ; surface class 0..5
    ; Decrement boost and oil-immunity timers
    lda car_boost,x
    beq @oil_t
    dec car_boost,x
@oil_t:
    lda car_oil_cd,x
    beq @surf
    dec car_oil_cd,x
@surf:
    lda tmp+3
    cmp #1                      ; dirt/grass drag
    bne @chk_boost
    lda car_spd,x
    cmp #16
    bcs @grass_cap
    jmp @chk_done
@grass_cap:
    lda #16
    sta car_spd,x
    jmp @chk_done
@chk_boost:
    cmp #3                      ; boost pad
    bne @chk_oil
.ifdef BOOST_FRAMES
    lda #BOOST_FRAMES
.else
    lda #30
.endif
    sta car_boost,x
    lda #48
    sta car_spd,x
    lda #SFX_BOOST
    jsr play_sfx
    ldx car_idx
    jmp @chk_done
@chk_oil:
    cmp #4                      ; oil slick (requires moving + no immunity cooldown)
    bne @chk_fin
    lda car_spin,x
    bne @chk_done
    lda car_oil_cd,x
    bne @chk_done
    lda car_spd,x
    cmp #8
    bcc @chk_done
    lda #16
    sta car_spin,x
    lda #64
    sta car_oil_cd,x
    lda #SFX_OIL
    jsr play_sfx
    ldx car_idx
    jmp @chk_done
@chk_fin:
    cmp #5                      ; finish line
    bne @chk_done
    lda car_wp,x
    cmp #4
    bcc @chk_done
    lda #0
    sta car_wp,x
    inc car_lap,x
    lda #SFX_LAP
    jsr play_sfx
    ldx car_idx
    cpx #0
    bne @chk_win_c
    ldx #2
    jsr add_score
    ldx car_idx
@chk_win_c:
    lda car_lap,x
    cmp #(TOTAL_LAPS + 1)
    bcc @chk_done
    cpx #0
    beq @p1_win
    lda #<STR_LOSE
    sta msg_ptr
    lda #>STR_LOSE
    sta msg_ptr+1
    lda #1
    sta next_state
    jmp show_message
@p1_win:
    jmp reach_exit
@chk_done:
    ; Enforce speed cap (TOP_SPEED normal, BOOST_SPEED boosted)
    lda #TOP_SPEED
    ldy car_boost,x
    beq @cap
    lda #BOOST_SPEED
@cap:
    cmp car_spd,x
    bcs @move
    sta car_spd,x
@move:
    lda car_spd,x
    lsr
    lsr
    lsr
    bne @has_step
    jmp @check_wp
@has_step:
    sta step_cnt
    ldy car_ang,x
@step:
    ; X += COS_16[ang] / 256 (signed 8.8)
    lda COS_16,y
    bmi @x_neg
    clc
    adc car_xsub,x
    sta car_xsub,x
    bcc @do_y
    inc car_x,x
    jmp @do_y
@x_neg:
    clc
    adc car_xsub,x
    sta car_xsub,x
    bcs @do_y
    dec car_x,x
@do_y:
    lda SIN_16,y
    bmi @y_neg
    clc
    adc car_ysub,x
    sta car_ysub,x
    bcc @next_s
    inc car_y,x
    jmp @next_s
@y_neg:
    clc
    adc car_ysub,x
    sta car_ysub,x
    bcs @next_s
    dec car_y,x
@next_s:
    dec step_cnt
    bne @step
    ; Wall collision check at new center
    lda car_y,x
    cmp #32
    bcc @hit_wall
    cmp #210
    bcs @hit_wall
    clc
    adc #8
    lsr
    lsr
    lsr
    lsr
    tay
    lda car_x,x
    clc
    adc #8
    lsr
    lsr
    lsr
    lsr
    jsr get_mt
    tay
    lda MT_COL,y
    cmp #2
    bne @check_wp
@hit_wall:
    lda car_old_x,x
    sta car_x,x
    lda car_old_y,x
    sta car_y,x
    lda car_spd,x
    lsr
    sta car_spd,x
    lda #SFX_BUMP
    jsr play_sfx
    ldx car_idx
@check_wp:
    ; Ordered checkpoint progression (0->1->2->3->4, where 4 heads East to finish line)
    ldy car_wp,x
    cpy #4
    bcs @done
    lda car_x,x
    sec
    sbc WP_X,y
    bpl @dx_p
    eor #$FF
    clc
    adc #1
@dx_p:
    cmp #32
    bcs @done
    lda car_y,x
    sec
    sbc WP_Y,y
    bpl @dy_p
    eor #$FF
    clc
    adc #1
@dy_p:
    cmp #32
    bcs @done
    inc car_wp,x
@done:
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
    lda #1
    sta jingle_mode
    lda #0
    sta jingle_idx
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

; ---------------------------------------------------------------- OAM rendering
draw_sprites:
    jsr hide_sprites
    ; Slot 0 reserved for Sprite 0 split HUD hit on scanline 19 (nametable row 2)
    lda #15
    ldx #SPR_HUD_S0
    jsr place_sprite0
    lda #4
    sta oam_i
    ; Rotate starting car draw slot every frame (OAM priority rotation)
    inc ent_rot
    lda ent_rot
    and #$01
    sta car_idx
    ldy #NUM_CARS
@cl:
    tya
    pha
    ldx car_idx
    lda car_x,x
    sta meta_x
    lda car_y,x
    sta meta_y
    txa                         ; palette 0 for P1, palette 1 for P2/CPU
    sta meta_pal
    lda #16
    sta meta_w
    ; Select horizontal or vertical car metasprite + H-flip from 16-angle heading
    lda car_ang,x
    and #$07
    cmp #2
    bcc @horiz
    cmp #6
    bcs @horiz
    lda #<META_CAR_V
    sta meta_ptr
    lda #>META_CAR_V
    sta meta_ptr+1
    lda #0
    sta meta_flip
    jmp @draw_c
@horiz:
    lda #<META_CAR_H
    sta meta_ptr
    lda #>META_CAR_H
    sta meta_ptr+1
    lda #0
    ldy car_ang,x
    cpy #4
    bcc @nf
    cpy #12
    bcs @nf
    lda #$40
@nf:
    sta meta_flip
@draw_c:
    jsr draw_metasprite
    lda car_idx
    eor #1
    sta car_idx
    pla
    tay
    dey
    bne @cl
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
    ; Lead (Pulse 1)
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
STR_CLEAR:    .byte "RACE CLEAR!", 0
STR_LOSE:     .byte "YOU LOSE! RETRY", 0
STR_1P:       .byte "1P VS CPU", 0
STR_2P:       .byte "2P VERSUS", 0
STR_CONGRATS: .byte "GRAND PRIX WINNER!", 0
STR_CREDITS:  .byte "MADE WITH MAKENES", 0

; Ordered track waypoints (SE, NE, NW, SW corners + East finish approach) and AI heading targets
WP_X:   .byte 208, 208,  36,  36, 128
WP_Y:   .byte 184,  56,  56, 196, 184
WP_ANG: .byte   0,  12,   8,   4,   0

; Variable metasprite tables: (dx, dy, tile, attr), terminated by $80
META_CAR_H:
    .byte 0, 0, $80, 0
    .byte 8, 0, $81, 0
    .byte 0, 8, $82, 0
    .byte 8, 8, $83, 0
    .byte $80

META_CAR_V:
    .byte 0, 0, $84, 0
    .byte 8, 0, $85, 0
    .byte 0, 8, $86, 0
    .byte 8, 8, $87, 0
    .byte $80

SFX_TABLE:
    .byte $04, $9A, $8A, $60, $18   ; boost
    .byte $04, $98, $89, $40, $10   ; lap chime
    .byte $0C, $1F, $00, $06, $18   ; oil slick
    .byte $0C, $1F, $00, $0C, $10   ; wall bump
    .byte $04, $98, $AB, $00, $42   ; win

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

