; makeNES Basketball engine (NROM / UNROM 512 / MMC3 mapper 4, ca65)
; 2-screen oblique 2.5D 3v3 court with Sprite 0 split HUD, dribble/passing/defender switch,
; shot meter + rim bounce + paint dunk (MMC3 Bank 15), 2P/CPU AI, 24s shot clock,
; DMC whistle/crowd SFX, and SRAM saves.

.include "config.inc"

.ifndef CONTEST_RADIUS
CONTEST_RADIUS = 16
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
ST_MSG      = 3
ST_PAUSE    = 4
ST_END      = 5
ST_CUTSCENE = 6

NUM_ACTORS  = 6                 ; 0..2 offense, 3..5 defense
SPR_BALL    = $B9
SPR_SHADOW  = $BA
SPR_IND     = $BB
SPR_METER   = $BC
SPR_CURSOR  = $AF
SPR_HUD_S0  = $2D

SFX_DRIB    = 0
SFX_PASS    = 1
SFX_SWISH   = 2
SFX_RIM     = 3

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
bb_owner:      .res 1           ; 0..5 player, $FF loose/airborne
bb_shot_meter: .res 1           ; 0..31 charge
bb_charging:   .res 1
bb_shot_clk:   .res 1
bb_clk_tick:   .res 1
bb_p1_pts:     .res 1
bb_cpu_pts:    .res 1
bb_dunk_t:     .res 1
def_idx:       .res 1
ball_x_lo:     .res 1
ball_x_hi:     .res 1
ball_y:        .res 1
ball_z:        .res 1
ball_vz:       .res 1
ball_vx:       .res 1
ball_vy:       .res 1
shot_val:      .res 1
shot_sweet:    .res 1
shot_active:   .res 1
level:         .res 1
next_state:    .res 1
two_player:    .res 1
sports_side:   .res 1           ; 0=P1 attacking, 1=CPU or P2 attacking
offense_cur:   .res 1
offense_new:   .res 1
defense_cur:   .res 1
defense_new:   .res 1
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
jingle_mode:   .res 1
hud_dirty:     .res 1
score:         .res 4
hiscore:       .res 4

.segment "OAM"
oam: .res 256

.segment "BSS"
act_x_lo:    .res NUM_ACTORS
act_x_hi:    .res NUM_ACTORS
act_y:       .res NUM_ACTORS
act_z:       .res NUM_ACTORS
act_idx:     .res 1
act_cnt:     .res 1
hud_buf:     .res 32
story_flags: .res 8
t_lo:        .res 1
t_hi:        .res 1
pass_cd:     .res 1
reset_t:     .res 1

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
    cmp #2
    bne @no_hud
    jsr flush_hud_row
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
    lda hud_dirty
    cmp #1
    bne @wf
    jsr build_hud_buf
    lda #2
    sta hud_dirty
@wf:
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
    jmp wait_frame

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
@pr:
    lda (ptr),y
    beq @done
    sta PPUDATA
    iny
    bne @pr
@done:
    rts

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
    lda #13
    jsr print_center
    lda #<STR_2P
    sta ptr
    lda #>STR_2P
    sta ptr+1
    lda #15
    jsr print_center
    lda #<STR_PRESS
    sta ptr
    lda #>STR_PRESS
    sta ptr+1
    lda #20
    jsr print_center
.ifdef MAPPER_4
    jsr sram_draw_continue
.endif
    lda #ST_TITLE
    sta state
    jmp screen_common

draw_title_sprite:
    jsr hide_sprites
    lda state
    cmp #ST_TITLE
    bne @done
    lda two_player
    beq @one
    lda #120
    jmp @put
@one:
    lda #104
@put:
    sta oam+0
    lda #SPR_CURSOR
    sta oam+1
    lda #0
    sta oam+2
    lda #72
    sta oam+3
@done:
    rts

show_message:
    jsr ppu_off
    lda #$FF
    jsr clear_nt
    lda next_state
    bne @won
    lda two_player
    beq @lost
    lda #<STR_P2_WIN
    sta ptr
    lda #>STR_P2_WIN
    jmp @draw
@lost:
    lda #<STR_LOSS
    sta ptr
    lda #>STR_LOSS
    jmp @draw
@won:
    lda #<STR_CLEAR
    sta ptr
    lda #>STR_CLEAR
@draw:
    sta ptr+1
    lda #12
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
    jsr select_ending_ptr
    lda #10
    jsr print_center
    lda #<STR_CONGRATS
    sta ptr
    lda #>STR_CONGRATS
    sta ptr+1
    lda #14
    jsr print_center
    lda #<STR_CREDITS
    sta ptr
    lda #>STR_CREDITS
    sta ptr+1
    lda #17
    jsr print_center
    lda #<STR_PRESS
    sta ptr
    lda #>STR_PRESS
    sta ptr+1
    lda #21
    jsr print_center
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
    sta bb_p1_pts
    sta bb_cpu_pts
    jsr clear_story_flags
    jsr try_start_intro_cutscene
    bcc @go_lvl
    rts
@go_lvl:
    jmp start_level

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
    lda #7
    jsr mmc3_chr_spr_hi
.endif
    ldx level
    lda LVL_DATA_LO,x
    sta ptr
    lda LVL_DATA_HI,x
    sta ptr+1
    lda #<level_ram
    sta tmp
    lda #>level_ram
    sta tmp+1
    ldx #4
    ldy #0
@cp:
    lda (ptr),y
    sta (tmp),y
    iny
    bne @cp
    inc ptr+1
    inc tmp+1
    dex
    bne @cp

    lda #0
    sta bb_p1_pts
    sta bb_cpu_pts
    sta bb_dunk_t
    sta sports_side
    sta reset_t
    jsr reset_possession
    jsr draw_court
    jsr build_hud_buf
    jsr flush_hud_row
    lda #0
    sta hud_dirty
    sta mus_idx
    sta mus_t
    sta jingle_mode
.ifdef STAGE_SONGS
    ldx level
    lda LVL_SONG,x
.else
    lda level
    cmp #2
    bcc @s0
    lda #2
    jmp @ss
@s0:
    lda #0
@ss:
.endif
    sta cur_song
    lda #ST_PLAY
    sta state
    lda #1
    sta s0_active
    jsr draw_sprites
    jmp ppu_on

reset_possession:
    ldx #0
@lp:
    lda INIT_X_LO,x
    sta act_x_lo,x
    lda INIT_X_HI,x
    sta act_x_hi,x
    lda INIT_Y,x
    sta act_y,x
    lda #0
    sta act_z,x
    inx
    cpx #NUM_ACTORS
    bne @lp
    lda #0
    sta bb_owner
    sta bb_shot_meter
    sta bb_charging
    sta shot_active
    sta ball_z
    sta ball_vz
    sta ball_vx
    sta ball_vy
    sta pass_cd
    lda #3
    sta def_idx
    lda #SHOT_CLOCK_INIT
    sta bb_shot_clk
    lda #60
    sta bb_clk_tick
    jmp sync_cam

sync_cam:
    ldx bb_owner
    cpx #3
    bcc @use_own
    ldx #0
@use_own:
    lda act_x_lo,x
    sta px_lo
    lda act_x_hi,x
    sta px_hi
    lda act_y,x
    sta py
    lda bb_owner
    cmp #NUM_ACTORS
    bcs @cam_from_ball
    lda act_x_lo,x
    sta ball_x_lo
    lda act_x_hi,x
    sta ball_x_hi
    lda act_y,x
    sta ball_y
@cam_from_ball:
    lda ball_x_lo
    sec
    sbc #112
    sta tmp
    lda ball_x_hi
    sbc #0
    bmi @c0
    bne @cm
    lda tmp
    jmp @sc
@c0:
    lda #0
    jmp @sc
@cm:
    lda #255
@sc:
    sta cam_lo
    sta play_cam_lo
    lda #0
    sta cam_hi
    sta play_nt_bit
    sta play_scroll_y
    rts

draw_court:
    lda #0
    sta t_lo
@col_loop:
    lda t_lo
    cmp #16
    bcc @nt0
    lda #$24
    sta tmp+3
    lda t_lo
    sec
    sbc #16
    asl
    sta tmp+2
    jmp @rows
@nt0:
    lda #$20
    sta tmp+3
    lda t_lo
    asl
    sta tmp+2
@rows:
    lda #0
    sta t_hi
@row_loop:
    lda t_lo
    ldy t_hi
    jsr get_mt
    tax
    lda t_hi
    lsr
    lsr
    clc
    adc tmp+3
    sta ptr+1
    lda t_hi
    and #3
    asl
    asl
    asl
    asl
    asl
    asl
    ora tmp+2
    sta ptr
    lda PPUSTATUS
    lda ptr+1
    sta PPUADDR
    lda ptr
    sta PPUADDR
    lda MT_TL,x
    sta PPUDATA
    lda MT_TR,x
    sta PPUDATA
    lda ptr
    clc
    adc #32
    sta ptr
    lda PPUSTATUS
    lda ptr+1
    sta PPUADDR
    lda ptr
    sta PPUADDR
    lda MT_BL,x
    sta PPUDATA
    lda MT_BR,x
    sta PPUDATA
    inc t_hi
    lda t_hi
    cmp #15
    bne @row_loop
    inc t_lo
    lda t_lo
    cmp #32
    beq @attrs
    jmp @col_loop
@attrs:
    lda #$23
    ldx #0
    jsr write_court_attrs
    lda #$27
    ldx #16
    jsr write_court_attrs
    ; Solid row-2 divider bar on NT0 & NT1 for reliable Sprite 0 split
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
    lda PPUSTATUS
    lda #$24
    sta PPUADDR
    lda #$40
    sta PPUADDR
    ldx #32
    lda #SPR_HUD_S0
@div2:
    sta PPUDATA
    dex
    bne @div2
    rts

write_court_attrs:
    sta ptr+1
    stx tmp+2
    lda PPUSTATUS
    lda ptr+1
    sta PPUADDR
    lda #$C0
    sta PPUADDR
    lda #0
    sta t_hi
@ar:
    lda #0
    sta t_lo
@ac:
    lda t_lo
    asl
    clc
    adc tmp+2
    sta tmp+3
    lda t_hi
    asl
    tay
    lda tmp+3
    jsr get_mt
    tax
    lda MT_PAL,x
    sta nmi_tmp
    lda tmp+3
    clc
    adc #1
    jsr get_mt
    tax
    lda MT_PAL,x
    asl
    asl
    ora nmi_tmp
    sta nmi_tmp
    iny
    cpy #15
    bcs @done_bl
    lda tmp+3
    jsr get_mt
    tax
    lda MT_PAL,x
    asl
    asl
    asl
    asl
    ora nmi_tmp
    sta nmi_tmp
    lda tmp+3
    clc
    adc #1
    jsr get_mt
    tax
    lda MT_PAL,x
    asl
    asl
    asl
    asl
    asl
    asl
    ora nmi_tmp
    sta nmi_tmp
@done_bl:
    lda t_hi
    bne @st
    lda #$FF
    sta nmi_tmp
@st:
    lda nmi_tmp
    sta PPUDATA
    inc t_lo
    lda t_lo
    cmp #8
    beq @nar
    jmp @ac
@nar:
    inc t_hi
    lda t_hi
    cmp #8
    beq @ad
    jmp @ar
@ad:
    rts

get_mt:
    stx tmp+1
    sta ptr
    asl
    asl
    asl
    sta tmp
    lda ptr
    lsr
    lsr
    lsr
    lsr
    lsr
    clc
    adc #>level_ram
    sta ptr+1
    tya
    lsr
    clc
    adc tmp
    tax
    lda level_ram,x
    sta tmp
    tya
    and #1
    beq @ev
    lda tmp
    lsr
    lsr
    lsr
    lsr
    jmp @out
@ev:
    lda tmp
    and #$0F
@out:
    ldx tmp+1
    rts

; Drive into two-point range, charge for a clean release, then shoot.
; Feed the same movement, contest and arc logic as a human attack.
cpu_offense:
    lda #0
    sta offense_new
    sta offense_cur
    lda shot_active
    ora reset_t
    bne @done
    lda act_x_hi
    beq @drive
    lda act_x_lo
    cmp #64
    bcc @drive
    lda bb_shot_meter
    cmp #18
    bcs @done
    lda #PAD_A
    sta offense_cur
    rts
@drive:
    lda #PAD_R
    sta offense_cur
@done:
    rts

change_possession:
    lda sports_side
    eor #1
    sta sports_side
    jsr reset_possession
    lda #1
    sta hud_dirty
    jmp draw_sprites

play_frame:
    jsr sports_controls
    lda bb_dunk_t
    beq @no_dk
    dec bb_dunk_t
    bne @no_dk
.ifdef MAPPER_4
    lda #7
    jsr mmc3_chr_spr_hi
.endif
@no_dk:
    lda reset_t
    beq @no_rst
    dec reset_t
    bne @rst_dr
    jmp change_possession
@rst_dr:
    jmp draw_sprites
@no_rst:
    lda pass_cd
    beq @no_pcd
    dec pass_cd
@no_pcd:
    ; A released ball beats the buzzer. Expire on the tick reaching zero.
    lda shot_active
    beq @clock
    jmp step_ball_arc
@clock:
    dec bb_clk_tick
    bne @clk_ok
    lda #60
    sta bb_clk_tick
    dec bb_shot_clk
    beq @sc_vio
    lda #1
    sta hud_dirty
    jmp @clk_ok
@sc_vio:
    lda #SFX_RIM
    jsr play_sfx
    jmp change_possession
@clk_ok:

@off_ctrl:
    ldx bb_owner
    cpx #3
    bcc @move_p1
    ldx #0
@move_p1:
    lda offense_cur
    and #PAD_R
    beq @ml
    lda act_x_lo,x
    clc
    adc #2
    sta act_x_lo,x
    lda act_x_hi,x
    adc #0
    sta act_x_hi,x
    ; Clamp right sideline at x <= 480 (hi=1, lo<=224)
    lda act_x_hi,x
    cmp #1
    bcc @ml
    lda act_x_lo,x
    cmp #224
    bcc @ml
    lda #224
    sta act_x_lo,x
@ml:
    lda offense_cur
    and #PAD_L
    beq @mu
    lda act_x_lo,x
    sec
    sbc #2
    sta act_x_lo,x
    lda act_x_hi,x
    sbc #0
    sta act_x_hi,x
    bpl @mu
    lda #0
    sta act_x_lo,x
    sta act_x_hi,x
@mu:
    lda offense_cur
    and #PAD_U
    beq @md
    lda act_y,x
    sec
    sbc #2
    cmp #96
    bcc @md
    sta act_y,x
@md:
    lda offense_cur
    and #PAD_D
    beq @dribble
    lda act_y,x
    clc
    adc #2
    cmp #202
    bcs @dribble
    sta act_y,x
@dribble:
    ; Triangle-wave ball_z bounce while dribbling
    lda frame
    and #15
    cmp #8
    bcc @dr_up
    eor #$0F
@dr_up:
    sta ball_z

    ; B passes to next offense teammate
    lda offense_new
    and #PAD_B
    beq @shot_btn
    lda pass_cd
    bne @shot_btn
    inc bb_owner
    lda bb_owner
    cmp #3
    bcc @p_ok
    lda #0
    sta bb_owner
@p_ok:
    lda #0
    sta bb_charging
    sta bb_shot_meter
    lda #12
    sta pass_cd
    lda #SFX_PASS
    jsr play_sfx
    jmp @def_ai

@shot_btn:
    lda offense_cur
    and #PAD_A
    beq @rel_a
    lda #1
    sta bb_charging
    lda bb_shot_meter
    cmp #31
    bcs @def_ai
    inc bb_shot_meter
    jmp @def_ai
@rel_a:
    lda bb_charging
    beq @def_ai
    ; Release A: launch 2.5D parabolic shot (or dunk inside paint x >= 416)
    lda #0
    sta bb_charging
    jsr launch_shot

@def_ai:
    ; Teammates advance right alongside ball handler
    lda frame
    and #3
    bne @run_def
    ldx #0
@tm:
    cpx bb_owner
    beq @tn
    lda act_x_hi,x
    cmp #1
    bcc @tadv
    lda act_x_lo,x
    cmp #180
    bcs @tn
@tadv:
    inc act_x_lo,x
    bne @tn
    inc act_x_hi,x
@tn:
    inx
    cpx #3
    bne @tm

@run_def:
    ; The human defender can select any guard on either port.
    lda sports_side
    ora two_player
    beq @cpu_d
    lda defense_new
    and #PAD_B
    beq @p2m
    inc def_idx
    lda def_idx
    cmp #6
    bcc @p2m
    lda #3
    sta def_idx
@p2m:
    ldx def_idx
    lda defense_cur
    and #PAD_R
    beq @p2l
    lda act_x_hi,x
    cmp #1
    bcc @p2r_ok
    lda act_x_lo,x
    cmp #224
    bcs @p2l
@p2r_ok:
    inc act_x_lo,x
    bne @p2l
    inc act_x_hi,x
@p2l:
    lda defense_cur
    and #PAD_L
    beq @p2u
    lda act_x_hi,x
    bne @p2l_ok
    lda act_x_lo,x
    cmp #17
    bcc @p2u
@p2l_ok:
    lda act_x_lo,x
    bne @p2ld
    dec act_x_hi,x
@p2ld:
    dec act_x_lo,x
@p2u:
    lda defense_cur
    and #PAD_U
    beq @p2d
    lda act_y,x
    cmp #81
    bcc @p2d
    dec act_y,x
@p2d:
    lda defense_cur
    and #PAD_D
    beq @p2_end
    lda act_y,x
    cmp #203
    bcs @p2_end
    inc act_y,x
@p2_end:
    jmp @end_f

@cpu_d:
    lda frame
    and #3
    bne @end_f
    ldx #3
@dl:
    lda act_x_lo,x
    cmp ball_x_lo
    lda act_x_hi,x
    sbc ball_x_hi
    bcc @dinc
    bne @left
    lda act_x_lo,x
    cmp ball_x_lo
    beq @dn
@left:
    lda act_x_lo,x
    bne @ddec
    dec act_x_hi,x
@ddec:
    dec act_x_lo,x
    jmp @dn
@dinc:
    inc act_x_lo,x
    bne @dn
    inc act_x_hi,x
@dn:
    inx
    cpx #6
    bne @dl

@end_f:
    jsr sync_cam
    jmp draw_sprites

; X is the shooter. A defender within CONTEST_RADIUS pixels on both axes contests a jumper.
; Compare full court coordinates so crossing x=256 cannot evade the check.
shot_is_open:
    ldy #3
@guard:
    lda act_x_lo,y
    sec
    sbc act_x_lo,x
    sta tmp
    lda act_x_hi,y
    sbc act_x_hi,x
    beq @positive
    cmp #$FF
    bne @next
    lda tmp
    cmp #(256-CONTEST_RADIUS)
    bcc @next
    jmp @vertical
@positive:
    lda tmp
    cmp #(CONTEST_RADIUS+1)
    bcs @next
@vertical:
    lda act_y,y
    sec
    sbc act_y,x
    clc
    adc #CONTEST_RADIUS
    cmp #(2*CONTEST_RADIUS+1)
    bcc @blocked
@next:
    iny
    cpy #6
    bne @guard
    sec
    rts
@blocked:
    clc
    rts

launch_shot:
    ldx bb_owner
    cpx #3
    bcc @ok_o
    ldx #0
@ok_o:
    ; Value: 3-pt if x < 256 (backcourt), else 2-pt
    lda #2
    sta shot_val
    lda act_x_hi,x
    bne @chk_sweet
    lda #3
    sta shot_val
@chk_sweet:
    lda #0
    sta shot_sweet
    lda bb_shot_meter
    cmp #12
    bcc @launch
    cmp #25
    bcs @launch
    jsr shot_is_open
    bcc @launch
    lda #1
    sta shot_sweet
@launch:
    ; Check dunk in the paint (hi==1 && lo>=160)
    lda act_x_hi,x
    beq @arc
    lda act_x_lo,x
    cmp #160
    bcc @arc
    lda #24
    sta act_z,x
    lda #40
    sta bb_dunk_t
    lda #1
    sta shot_sweet
.ifdef MAPPER_4
    lda #15
    jsr mmc3_chr_spr_hi
    lda #2
    jsr play_dmc
.endif
@arc:
    lda #$FF
    sta bb_owner
    lda #1
    sta shot_active
    lda #3
    sta ball_vx
    lda #0
    sta ball_vy
    lda #12
    sta ball_z
    lda #5
    sta ball_vz
    lda #SFX_PASS
    jsr play_sfx
.ifdef MAPPER_4
    lda bb_dunk_t
    bne @arc_done
    lda #1
    jsr play_dmc
@arc_done:
.endif
    rts

step_ball_arc:
    lda ball_x_lo
    clc
    adc ball_vx
    sta ball_x_lo
    lda ball_x_hi
    adc #0
    sta ball_x_hi
    lda ball_z
    clc
    adc ball_vz
    sta ball_z
    lda frame
    and #3
    bne @chk_rim
    dec ball_vz
@chk_rim:
    lda ball_z
    bmi @landed
    jmp @arc_dr
@landed:
    lda #0
    sta ball_z
    sta shot_active
    sta bb_shot_meter
    lda shot_sweet
    bne @made
    jmp @miss
@made:
    lda sports_side
    beq @home
    lda bb_cpu_pts
    clc
    adc shot_val
    sta bb_cpu_pts
    lda #SFX_SWISH
    jsr play_sfx
    lda #1
    sta hud_dirty
    lda bb_cpu_pts
    cmp #MATCH_POINTS
    bcs @lost
    jmp @rst
@lost:
    jmp sports_loss
@home:
    lda bb_p1_pts
    clc
    adc shot_val
    sta bb_p1_pts
    jsr add_score_shot
    lda #SFX_SWISH
    jsr play_sfx
.ifdef MAPPER_4
    lda #2
    jsr play_dmc
    jsr sram_save
.endif
    lda #1
    sta hud_dirty
    lda bb_p1_pts
    cmp #MATCH_POINTS
    bcc @rst
    inc level
    lda level
    cmp #NUM_LEVELS
    bcc @next_lvl
    lda #2
    sta next_state
    jsr try_start_cutscene
    bcc @win_all
    rts
@next_lvl:
    lda #1
    sta next_state
    jsr try_start_cutscene
    bcc @sm
    rts
@sm:
    jmp show_message
@win_all:
    jmp show_ending
@miss:
    lda #SFX_RIM
    jsr play_sfx
@rst:
    lda #40
    sta reset_t
@arc_dr:
    jsr sync_cam
    jmp draw_sprites

add_score_shot:
    lda score+3
    clc
    adc shot_val
    sta score+3
    ldx #3
@c:
    lda score,x
    cmp #10
    bcc @n
    sec
    sbc #10
    sta score,x
    cpx #0
    beq @n
    inc score-1,x
@n:
    dex
    bpl @c
    ; Update hiscore if score > hiscore
    ldx #0
@hs_cmp:
    lda score,x
    cmp hiscore,x
    bcc @hs_done
    bne @hs_copy
    inx
    cpx #4
    bne @hs_cmp
    rts
@hs_copy:
    ldx #0
@hs_cl:
    lda score,x
    sta hiscore,x
    inx
    cpx #4
    bne @hs_cl
@hs_done:
    rts

; HUD row 1 ($2020..$203F): "P1 00-00 CPU  SC24   G1"
build_hud_buf:
    ldx #0
    lda #' '
@cl:
    sta hud_buf,x
    inx
    cpx #32
    bne @cl
    lda #'P'
    sta hud_buf+1
    lda #'1'
    sta hud_buf+2
    lda bb_p1_pts
    jsr dec2_to_tmp
    lda tmp+0
    ora #'0'
    sta hud_buf+4
    lda tmp+1
    ora #'0'
    sta hud_buf+5
    lda #'-'
    sta hud_buf+6
    lda bb_cpu_pts
    jsr dec2_to_tmp
    lda tmp+0
    ora #'0'
    sta hud_buf+7
    lda tmp+1
    ora #'0'
    sta hud_buf+8
    jsr sports_hud
    lda #'S'
    sta hud_buf+16
    lda #'C'
    sta hud_buf+17
    lda bb_shot_clk
    jsr dec2_to_tmp
    lda tmp+0
    ora #'0'
    sta hud_buf+18
    lda tmp+1
    ora #'0'
    sta hud_buf+19
    lda #'G'
    sta hud_buf+23
    lda level
    clc
    adc #'1'
    sta hud_buf+24
    rts

dec2_to_tmp:
    ldy #0
@sub:
    cmp #10
    bcc @d
    sec
    sbc #10
    iny
    jmp @sub
@d:
    sty tmp+0
    sta tmp+1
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

draw_sprites:
    jsr hide_sprites
    lda #15
    ldx #SPR_HUD_S0
    jsr place_sprite0
    lda #4
    sta oam_i

    inc ent_rot
    lda ent_rot
    cmp #NUM_ACTORS
    bcc @rk
    lda #0
    sta ent_rot
@rk:
    sta act_idx
    lda #NUM_ACTORS
    sta act_cnt
@al:
    ldx act_idx
    lda act_x_lo,x
    sec
    sbc cam_lo
    sta meta_x
    lda act_x_hi,x
    sbc cam_hi
    bne @skip_a
    lda act_y,x
    sec
    sbc act_z,x
    sta meta_y
    lda #16
    sta meta_w
    lda #0
    sta meta_flip
    cpx #3
    bcc @off_p
    lda sports_side
    eor #1
    sta meta_pal
    lda #<META_DEF
    sta meta_ptr
    lda #>META_DEF
    sta meta_ptr+1
    jmp @dr_a
@off_p:
    lda sports_side
    sta meta_pal
    lda frame
    and #8
    beq @pf0
    lda #<META_OFF_B
    sta meta_ptr
    lda #>META_OFF_B
    sta meta_ptr+1
    jmp @dr_a
@pf0:
    lda #<META_OFF_A
    sta meta_ptr
    lda #>META_OFF_A
    sta meta_ptr+1
@dr_a:
    jsr draw_metasprite
@skip_a:
    inc act_idx
    lda act_idx
    cmp #NUM_ACTORS
    bcc @an
    lda #0
    sta act_idx
@an:
    dec act_cnt
    bne @al

    ; Active basketball + shadow
    lda ball_x_lo
    sec
    sbc cam_lo
    sta tmp+0
    lda ball_x_hi
    sbc cam_hi
    bne @meter
    ldx oam_i
    cpx #$F0
    bcs @meter
    lda ball_y
    clc
    adc #10
    sta oam,x
    lda #SPR_SHADOW
    sta oam+1,x
    lda #2
    sta oam+2,x
    lda tmp+0
    clc
    adc #4
    sta oam+3,x
    inx
    inx
    inx
    inx
    lda ball_y
    sec
    sbc ball_z
    sta oam,x
    lda #SPR_BALL
    sta oam+1,x
    lda #2
    sta oam+2,x
    lda tmp+0
    clc
    adc #4
    sta oam+3,x
    inx
    inx
    inx
    inx
    stx oam_i

@meter:
    ; Show shot-meter pip sprite near top-right when charging
    lda bb_charging
    beq @chk_dunk
    ldx oam_i
    cpx #$F8
    bcs @chk_dunk
    lda #26
    sta oam,x
    lda #SPR_METER
    sta oam+1,x
    lda #2
    sta oam+2,x
    lda bb_shot_meter
    clc
    adc #196
    sta oam+3,x
    inx
    inx
    inx
    inx
    stx oam_i

@chk_dunk:
    lda bb_dunk_t
    beq @ds_done
    lda #180
    sta meta_x
    lda #96
    sta meta_y
    lda #0
    sta meta_flip
    lda #2
    sta meta_pal
    lda #16
    sta meta_w
    lda #<META_BURST
    sta meta_ptr
    lda #>META_BURST
    sta meta_ptr+1
    jsr draw_metasprite
@ds_done:
    rts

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
STR_CLEAR:    .byte "MATCH WIN!", 0
STR_1P:       .byte "1P VS CPU", 0
STR_2P:       .byte "2P VERSUS", 0
STR_CONGRATS: .byte "FINALS CHAMPION!", 0
STR_CREDITS:  .byte "MADE WITH MAKENES", 0

INIT_X_LO: .byte 120, 176, 176, 200, 240, 240
INIT_X_HI: .byte   0,   0,   0,   0,   0,   0
INIT_Y:    .byte 136, 104, 172, 136, 104, 172

META_OFF_A:
    .byte 0, 0, $80, 0,  8, 0, $81, 0,  0, 8, $82, 0,  8, 8, $83, 0,  $80
META_OFF_B:
    .byte 0, 0, $84, 0,  8, 0, $85, 0,  0, 8, $86, 0,  8, 8, $87, 0,  $80
META_DEF:
    .byte 0, 0, $88, 0,  8, 0, $89, 0,  0, 8, $8A, 0,  8, 8, $8B, 0,  $80
META_BURST:
    .byte 0, 0, $C0, 0,  8, 0, $C1, 0,  0, 8, $C2, 0,  8, 8, $C3, 0,  $80

SFX_TABLE:
    .byte $04, $98, $89, $60, $18   ; dribble
    .byte $04, $9A, $8A, $40, $10   ; pass
    .byte $04, $98, $AB, $00, $42   ; swish
    .byte $0C, $1F, $00, $0C, $10   ; rim bounce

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

