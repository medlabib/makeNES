; makeNES Football engine (NROM / UNROM 512 / MMC3 mapper 4, ca65)
; 2-screen horizontal gridiron with Sprite 0 split HUD, play-calling -> snap -> live action ->
; whistle -> TD loop, 10 staggered actors with OAM rotation, 2.5D ball arc + shadow,
; 2P/CPU AI, DMC SFX, and SRAM saves.

.include "config.inc"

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

PH_PLAYCALL = 0
PH_LIVE     = 1
PH_WHISTLE  = 2
PH_TD       = 3

NUM_ACTORS  = 10                ; 0..4 offense (QB,RB,WR1,WR2,OL), 5..9 defense
SPR_BALL    = $B8
SPR_SHADOW  = $BA
SPR_IND     = $BB
SPR_CURSOR  = $AF
SPR_HUD_S0  = $2D

SFX_SNAP    = 0
SFX_PASS    = 1
SFX_TACKLE  = 2
SFX_TD      = 3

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
fb_down:       .res 1
fb_phase:      .res 1
fb_play:       .res 1
fb_timer:      .res 1
fb_qtr:        .res 1
fb_cpu_pts:    .res 1
los_lo:        .res 1
los_hi:        .res 1
first_lo:      .res 1
first_hi:      .res 1
ball_owner:    .res 1
ball_x_lo:     .res 1
ball_x_hi:     .res 1
ball_y:        .res 1
ball_z:        .res 1
ball_vz:       .res 1
ball_vx:       .res 1
ball_vy:       .res 1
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
act_idx:     .res 1
hud_buf:     .res 32
story_flags: .res 8
ball_z_sub:  .res 1
act_cnt:     .res 1
t_lo:        .res 1
t_hi:        .res 1
tgt_x_lo:    .res 1
tgt_x_hi:    .res 1
tgt_y:       .res 1
burst_on:    .res 1
p1_pts:      .res 1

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
    sta p1_pts
    sta fb_cpu_pts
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

    lda #1
    sta fb_down
    sta fb_qtr
    lda #0
    sta fb_play
    sta sports_side
    sta burst_on
    sta p1_pts
    sta fb_cpu_pts
    lda #144
    sta los_lo
    lda #0
    sta los_hi
    lda #224
    sta first_lo
    lda #0
    sta first_hi
    jsr setup_formation
    jsr draw_field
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

; Draw 32x15 horizontal gridiron across NT0 ($2000) and NT1 ($2400).
draw_field:
    ; Fill NT0 ($2000..$23BF) and NT1 ($2400..$27BF) with base tiles
    lda #0
    sta t_lo                    ; col 0..31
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
    sta t_hi                    ; row 0..14
@row_loop:
    lda t_lo
    ldy t_hi
    jsr get_mt
    tax                         ; metatile id
    ; Compute VRAM address: base_hi = tmp+3 + (row>>2), lo = ((row&3)<<6) + col*2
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
    ; Write attribute tables for NT0 ($23C0) and NT1 ($27C0) using nmi_tmp
    lda #$23
    ldx #0
    jsr write_field_attrs
    lda #$27
    ldx #16
    jsr write_field_attrs
    ; Solid row-2 divider bar on NT0 ($2040..$205F) for Sprite 0 hit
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
    ; Solid divider on NT1 row 2 ($2440..$245F) so scrolling looks uniform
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

write_field_attrs:
    sta ptr+1
    stx tmp+2                   ; base col offset (0 or 16)
    lda PPUSTATUS
    lda ptr+1
    sta PPUADDR
    lda #$C0
    sta PPUADDR
    lda #0
    sta t_hi                    ; attr row 0..7
@ar:
    lda #0
    sta t_lo                    ; attr col 0..7
@ac:
    ; Determine 4 quadrants (TL, TR, BL, BR) using MT_PAL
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
    ; Force HUD attr row 0 to palette 3 (white text on dark/green header)
    lda t_hi
    bne @st_a
    lda #$FF
    sta nmi_tmp
@st_a:
    lda nmi_tmp
    sta PPUDATA
    inc t_lo
    lda t_lo
    cmp #8
    beq @next_ar
    jmp @ac
@next_ar:
    inc t_hi
    lda t_hi
    cmp #8
    beq @ad
    jmp @ar
@ad:
    rts

; Get metatile at col A (0..31), row Y (0..14) -> A (preserves X and Y).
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

; Arrange 5 offense + 5 defense actors on 5 staggered Y lanes (56, 84, 112, 140, 168)
; so no scanline exceeds 8 hardware sprites (2 actors x 2 = 4 sprites + ball/shadow <= 6).
setup_formation:
    ; QB (0) behind LOS; RB (1), WR1 (2), WR2 (3), OL (4)
    lda los_lo
    sec
    sbc #24
    sta act_x_lo+0
    lda los_hi
    sbc #0
    sta act_x_hi+0
    lda #112
    sta act_y+0

    ldx #1
@off_set:
    lda los_lo
    sec
    sbc #12
    sta act_x_lo,x
    lda los_hi
    sbc #0
    sta act_x_hi,x
    lda LANE_Y,x
    sta act_y,x
    inx
    cpx #5
    bne @off_set

    ; Place WR1/WR2/OL at LOS
    lda los_lo
    sta act_x_lo+2
    sta act_x_lo+3
    sta act_x_lo+4
    lda los_hi
    sta act_x_hi+2
    sta act_x_hi+3
    sta act_x_hi+4

    ; Defense (5..9) staggered in front of LOS
    ldx #0
@def_set:
    txa
    tay
    lda los_lo
    clc
    adc DEF_OFF,y
    sta act_x_lo+5,x
    lda los_hi
    adc #0
    sta act_x_hi+5,x
    lda DEF_Y,x
    sta act_y+5,x
    inx
    cpx #5
    bne @def_set

    lda #0
    sta ball_owner
    sta ball_z
    sta ball_vz
    sta ball_vx
    sta ball_vy
    sta fb_phase
    lda #30
    sta fb_timer
    jsr sync_player_cam
    rts

sync_player_cam:
    ldx ball_owner
    cpx #5
    bcc @use_own
    ; Track the flight without snapping the ball back to the QB every frame.
    lda ball_x_lo
    sta px_lo
    lda ball_x_hi
    sta px_hi
    lda ball_y
    sta py
    jmp @camera
@use_own:
    lda act_x_lo,x
    sta px_lo
    sta ball_x_lo
    lda act_x_hi,x
    sta px_hi
    sta ball_x_hi
    lda act_y,x
    sta py
    sta ball_y
@camera:
    ; Camera tracks px - 96, clamped to 0..255
    lda px_lo
    sec
    sbc #96
    sta tmp
    lda px_hi
    sbc #0
    bmi @cl_0
    bne @cl_max
    lda tmp
    jmp @st_cam
@cl_0:
    lda #0
    jmp @st_cam
@cl_max:
    lda #255
@st_cam:
    sta cam_lo
    sta play_cam_lo
    lda #0
    sta cam_hi
    sta play_nt_bit
    sta play_scroll_y
    rts

; Allow a half-second to position the defense before an automatic snap.
cpu_offense:
    lda #0
    sta offense_cur
    sta offense_new
    lda fb_phase
    beq @snap
    lda #PAD_R
    sta offense_cur
    rts
@snap:
    dec fb_timer
    bne @done
    lda #PAD_A
    sta offense_new
@done:
    rts

play_frame:
    jsr sports_controls
    lda fb_phase
    cmp #PH_PLAYCALL
    bne @not_pc
    jmp step_playcall
@not_pc:
    cmp #PH_LIVE
    bne @not_lv
    jmp step_live
@not_lv:
    cmp #PH_WHISTLE
    bne @not_wh
    jmp step_whistle
@not_wh:
    jmp step_td

step_playcall:
    lda offense_new
    and #PAD_U
    beq @nd
    dec fb_play
    bpl @uh
    lda #2
    sta fb_play
@uh:
    lda #1
    sta hud_dirty
@nd:
    lda offense_new
    and #PAD_D
    beq @ns
    inc fb_play
    lda fb_play
    cmp #3
    bcc @dh
    lda #0
    sta fb_play
@dh:
    lda #1
    sta hud_dirty
@ns:
    lda offense_new
    and #(PAD_A | PAD_B)
    beq @dr
    lda #PH_LIVE
    sta fb_phase
    lda #SFX_SNAP
    jsr play_sfx
.ifdef MAPPER_4
    lda #1
    jsr play_dmc
.endif
    lda #1
    sta hud_dirty
@dr:
    jsr sync_player_cam
    jmp draw_sprites

step_live:
    ; Move ball carrier (if offense owns ball)
    lda ball_owner
    cmp #5
    bcc @carrier
    jmp @air_ball
@carrier:
    tax
    lda #1
    sta tmp                     ; speed
    lda offense_cur
    and #PAD_A
    beq @nosp
    lda #2
    sta tmp
@nosp:
    lda offense_cur
    and #PAD_R
    beq @nl
    lda act_x_lo,x
    clc
    adc tmp
    sta act_x_lo,x
    lda act_x_hi,x
    adc #0
    sta act_x_hi,x
@nl:
    lda offense_cur
    and #PAD_L
    beq @nu
    lda act_x_lo,x
    sec
    sbc tmp
    sta act_x_lo,x
    lda act_x_hi,x
    sbc #0
    sta act_x_hi,x
    bpl @chk_min_x
    lda #0
    sta act_x_hi,x
    lda #16
    sta act_x_lo,x
    jmp @nu
@chk_min_x:
    bne @nu
    lda act_x_lo,x
    cmp #16
    bcs @nu
    lda #16
    sta act_x_lo,x
@nu:
    lda offense_cur
    and #PAD_U
    beq @nd2
    lda act_y,x
    sec
    sbc tmp
    cmp #48
    bcc @nd2
    sta act_y,x
@nd2:
    lda offense_cur
    and #PAD_D
    beq @chk_throw
    lda act_y,x
    clc
    adc tmp
    cmp #198
    bcs @chk_throw
    sta act_y,x
@chk_throw:
    ; B throws a 2.5D parabolic pass downfield to WR1 (act 2) or WR2 (act 3)
    lda offense_new
    and #PAD_B
    beq @routes
    lda ball_owner
    bne @routes
    jsr throw_pass
    jmp @routes

@air_ball:
    ; Advance airborne 2.5D football arc
    lda ball_x_lo
    clc
    adc ball_vx
    sta ball_x_lo
    lda ball_x_hi
    adc #0
    sta ball_x_hi
    lda ball_y
    clc
    adc ball_vy
    sta ball_y
    ; Vertical z arc update
    lda ball_z
    clc
    adc ball_vz
    sta ball_z
    lda frame
    and #3
    bne @chk_land
    dec ball_vz
@chk_land:
    lda ball_z
    bpl @routes
    ; Land pass: transfer possession to WR1 (act 2) at landing spot
    lda #0
    sta ball_z
    lda #2
    sta ball_owner
    lda ball_x_lo
    sta act_x_lo+2
    lda ball_x_hi
    sta act_x_hi+2
    lda ball_y
    sta act_y+2
    lda #SFX_PASS
    jsr play_sfx

@routes:
    ; Move WR1/WR2 downfield & RB slightly ahead
    lda frame
    and #1
    bne @def_ai
    ldx #1
@rl:
    cpx ball_owner
    beq @rn
    lda act_x_lo,x
    clc
    adc #1
    sta act_x_lo,x
    lda act_x_hi,x
    adc #0
    sta act_x_hi,x
    cmp #2
    bcc @rn
    lda #1
    sta act_x_hi,x
    lda #220
    sta act_x_lo,x
@rn:
    inx
    cpx #5
    bne @rl

@def_ai:
    ; The defending human controls actor 5. CPU defense tracks the ball.
    lda sports_side
    ora two_player
    beq @cpu_def
    lda defense_cur
    and #PAD_R
    beq @p2l
    lda act_x_hi+5
    cmp #1
    bcc @p2r_ok
    lda act_x_lo+5
    cmp #224
    bcs @p2l
@p2r_ok:
    inc act_x_lo+5
    bne @p2l
    inc act_x_hi+5
@p2l:
    lda defense_cur
    and #PAD_L
    beq @p2u
    lda act_x_hi+5
    bne @p2l_ok
    lda act_x_lo+5
    cmp #17
    bcc @p2u
@p2l_ok:
    lda act_x_lo+5
    bne @p2ld
    dec act_x_hi+5
@p2ld:
    dec act_x_lo+5
@p2u:
    lda defense_cur
    and #PAD_U
    beq @p2d
    lda act_y+5
    cmp #49
    bcc @p2d
    dec act_y+5
@p2d:
    lda defense_cur
    and #PAD_D
    beq @p2_end
    lda act_y+5
    cmp #197
    bcs @p2_end
    inc act_y+5
@p2_end:
    jmp @chk_td

@cpu_def:
    lda frame
    and #3
    bne @chk_td
    ; The lead defender closes the vertical gap while the others cover lanes.
    lda act_y+5
    cmp ball_y
    beq @track_x
    bcc @down
    dec act_y+5
    jmp @track_x
@down:
    inc act_y+5
@track_x:
    ldx #5
@dl:
    lda act_x_lo,x
    cmp ball_x_lo
    lda act_x_hi,x
    sbc ball_x_hi
    bcc @dr2
    lda act_x_lo,x
    bne @dld
    dec act_x_hi,x
@dld:
    dec act_x_lo,x
    jmp @dy
@dr2:
    inc act_x_lo,x
    bne @dy
    inc act_x_hi,x
@dy:
    inx
    cpx #10
    bne @dl

@chk_td:
    jsr sync_player_cam
    ; Touchdown check: ball_owner < 5 and x >= 464 (hi>=2 or hi==1 && lo>=208)
    lda ball_owner
    cmp #5
    bcc :+
    jmp @chk_end
:
    lda ball_x_hi
    cmp #2
    bcs @is_td
    cmp #1
    bcc @chk_tackle
    lda ball_x_lo
    cmp #208
    bcc @chk_tackle
@is_td:
    ; TOUCHDOWN!
    lda #PH_TD
    sta fb_phase
    lda #75
    sta fb_timer
    lda #1
    sta burst_on
    lda sports_side
    beq @home_td
    lda fb_cpu_pts
    clc
    adc #TD_POINTS
    sta fb_cpu_pts
    jmp @celebrate
@home_td:
    lda p1_pts
    clc
    adc #TD_POINTS
    sta p1_pts
    jsr add_score_td
@celebrate:
.ifdef MAPPER_4
    lda #15
    jsr mmc3_chr_spr_hi
    lda #2
    jsr play_dmc
    jsr sram_save
.endif
    lda #SFX_TD
    jsr play_sfx
    lda #1
    sta hud_dirty
    jmp @chk_end

@chk_tackle:
    ; 16-bit signed X delta across the 255/256 seam + Y proximity check
    ldx #5
@tl:
    lda act_x_lo,x
    sec
    sbc ball_x_lo
    sta tmp+0
    lda act_x_hi,x
    sbc ball_x_hi
    beq @dx_pos
    cmp #$FF
    bne @tn
    lda tmp+0
.ifdef TACKLE_RADIUS
    cmp #(256-TACKLE_RADIUS)
.else
    cmp #$F6
.endif
    bcc @tn
    jmp @chk_ty
@dx_pos:
    lda tmp+0
.ifdef TACKLE_RADIUS
    cmp #(TACKLE_RADIUS+1)
.else
    cmp #10
.endif
    bcs @tn
@chk_ty:
    lda act_y,x
    sec
    sbc ball_y
    bpl @ty
    eor #$FF
    clc
    adc #1
@ty:
.ifdef TACKLE_RADIUS
    cmp #(TACKLE_RADIUS+1)
.else
    cmp #12
.endif
    bcs @tn
    ; Tackled!
    lda #PH_WHISTLE
    sta fb_phase
    lda #50
    sta fb_timer
    lda #SFX_TACKLE
    jsr play_sfx
.ifdef MAPPER_4
    lda #0
    jsr play_dmc
.endif
    jmp @chk_end
@tn:
    inx
    cpx #10
    bne @tl

@chk_end:
    jmp draw_sprites

throw_pass:
    lda #$FF
    sta ball_owner
    lda #4
    sta ball_vx
    lda #0
    sta ball_vy
    lda #8
    sta ball_z
    lda #4
    sta ball_vz
    lda #SFX_PASS
    jsr play_sfx
.ifdef MAPPER_4
    lda #1
    jsr play_dmc
.endif
    rts

step_whistle:
    dec fb_timer
    beq @resolve
    jmp @w_done
@resolve:
    ; Update LOS to tackled position; reset down on first down (ball_x >= first_x)
    lda ball_x_lo
    sta los_lo
    lda ball_x_hi
    sta los_hi
    ; Leave room behind the line of scrimmage for the next quarterback.
    bne @check_first
    lda los_lo
    cmp #40
    bcs @check_first
    lda #40
    sta los_lo
@check_first:
    lda ball_x_lo
    cmp first_lo
    lda ball_x_hi
    sbc first_hi
    bcc @adv_down
    lda #1
    sta fb_down
    lda los_lo
    clc
    adc #80
    sta first_lo
    lda los_hi
    adc #0
    sta first_hi
    jmp @next_p
@adv_down:
    inc fb_down
    lda fb_down
    cmp #5
    bcc @next_p
    jmp change_drive
@next_p:
    jsr setup_formation
    lda #1
    sta hud_dirty
@w_done:
    jmp draw_sprites

step_td:
    dec fb_timer
    beq @resolve
    jmp draw_sprites
@resolve:
    lda #0
    sta burst_on
.ifdef MAPPER_4
    lda #7
    jsr mmc3_chr_spr_hi
.endif
    lda sports_side
    beq @check_p1
    lda fb_cpu_pts
    cmp #MATCH_POINTS
    bcc change_drive
    jmp sports_loss
@check_p1:
    lda p1_pts
    cmp #MATCH_POINTS
    bcc change_drive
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
    bcc @show_c
    rts
@show_c:
    jmp show_message
@win_all:
    jmp show_ending
change_drive:
    lda sports_side
    eor #1
    sta sports_side
    lda #0
    sta fb_play
    lda #1
    sta fb_down
    lda #144
    sta los_lo
    lda #0
    sta los_hi
    lda #224
    sta first_lo
    lda #0
    sta first_hi
    jsr setup_formation
    lda #1
    sta hud_dirty
    jmp draw_sprites

add_score_td:
    lda score+3
    clc
    adc #TD_POINTS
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

; HUD row 1 ($2020..$203F): "P1 00-00 CPU  Q1 1D  RUN"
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
    lda p1_pts
    jsr dec2_to_tmp
    lda tmp+0
    ora #'0'
    sta hud_buf+4
    lda tmp+1
    ora #'0'
    sta hud_buf+5
    lda #'-'
    sta hud_buf+6
    lda fb_cpu_pts
    jsr dec2_to_tmp
    lda tmp+0
    ora #'0'
    sta hud_buf+7
    lda tmp+1
    ora #'0'
    sta hud_buf+8
    jsr sports_hud
    lda #'Q'
    sta hud_buf+15
    lda level
    clc
    adc #'1'
    sta hud_buf+16
    lda fb_down
    clc
    adc #'0'
    sta hud_buf+19
    lda #'D'
    sta hud_buf+20
    ldx fb_play
    lda PLAY_CH1,x
    sta hud_buf+22
    lda PLAY_CH2,x
    sta hud_buf+23
    lda PLAY_CH3,x
    sta hud_buf+24
    lda PLAY_CH4,x
    sta hud_buf+25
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

; OAM rendering with Sprite 0 split marker, OAM rotation across 10 actors, and 2.5D ball/shadow.
draw_sprites:
    jsr hide_sprites
    lda #15
    ldx #SPR_HUD_S0
    jsr place_sprite0
    lda #4
    sta oam_i

    ; Rotate start index across NUM_ACTORS (0..9)
    inc ent_rot
    lda ent_rot
    cmp #NUM_ACTORS
    bcc @rot_ok
    lda #0
    sta ent_rot
@rot_ok:
    sta act_idx
    lda #NUM_ACTORS
    sta act_cnt
@al:
    ldx act_idx
    ; Screen X = act_x - cam_lo (skip if off-screen)
    lda act_x_lo,x
    sec
    sbc cam_lo
    sta meta_x
    lda act_x_hi,x
    sbc cam_hi
    bne @skip_a
    lda act_y,x
    sta meta_y
    lda #16
    sta meta_w
    lda #0
    sta meta_flip
    cpx #5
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
    bcc @anext
    lda #0
    sta act_idx
@anext:
    dec act_cnt
    bne @al

    ; Draw active football + ground shadow when visible
    lda ball_x_lo
    sec
    sbc cam_lo
    sta tmp+0
    lda ball_x_hi
    sbc cam_hi
    bne @chk_burst
    ldx oam_i
    cpx #$F8
    bcs @chk_burst
    lda ball_z
    beq @ball_only
    ; Ground shadow at (ball_x - cam, ball_y + 10)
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
@ball_only:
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

@chk_burst:
    lda burst_on
    beq @ds_done
    lda #112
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
STR_CLEAR:    .byte "GAME WIN!", 0
STR_1P:       .byte "1P VS CPU", 0
STR_2P:       .byte "2P VERSUS", 0
STR_CONGRATS: .byte "BOWL CHAMPION!", 0
STR_CREDITS:  .byte "MADE WITH MAKENES", 0

LANE_Y:  .byte 112, 140, 56, 168, 84
DEF_OFF: .byte  64,  56, 68,  68, 44
DEF_Y:   .byte  92, 128, 64, 160, 184

PLAY_CH1: .byte 'R', 'P', 'B'
PLAY_CH2: .byte 'U', 'A', 'O'
PLAY_CH3: .byte 'N', 'S', 'M'
PLAY_CH4: .byte ' ', 'S', 'B'

META_OFF_A:
    .byte 0, 0, $80, 0,  8, 0, $81, 0,  0, 8, $82, 0,  8, 8, $83, 0,  $80
META_OFF_B:
    .byte 0, 0, $84, 0,  8, 0, $85, 0,  0, 8, $86, 0,  8, 8, $87, 0,  $80
META_DEF:
    .byte 0, 0, $88, 0,  8, 0, $89, 0,  0, 8, $8A, 0,  8, 8, $8B, 0,  $80
META_BURST:
    .byte 0, 0, $C0, 0,  8, 0, $C1, 0,  0, 8, $C2, 0,  8, 8, $C3, 0,  $80

SFX_TABLE:
    .byte $04, $98, $89, $60, $18   ; snap
    .byte $04, $9A, $8A, $40, $10   ; pass
    .byte $0C, $1F, $00, $0C, $10   ; tackle
    .byte $04, $98, $AB, $00, $42   ; touchdown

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

