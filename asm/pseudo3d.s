; makeNES MMC3 Pseudo-3D Racing Engine (Rad Racer / OutRun style, Mapper 4 / TxROM)
; Features:
; - Real MMC3 scanline IRQs ($C000-$E001) rewriting PPUSCROLL X across 12 perspective road bands
; - NMI palette cycling (grass & rumble stripes) for smooth 60fps forward-speed illusion
; - 3 depth-scaled car sprite tiers from MMC3 Bank 1 CHR (8x8 far, 16x16 mid, 32x16 near)
; - APU DMC 1-bit DPCM sound effects ($4010-$4013) + 3-song 4-channel APU music
; - Battery-backed PRG-RAM ($6000-$7FFF) checksummed high-score / progress persistence
; - Story/cutscene/multi-ending support

.include "config.inc"           ; MIRRORING, NUM_LEVELS, PRG_BANKS, CHR_BANKS

.segment "HEADER"
    .byte "NES", $1A, PRG_BANKS, CHR_BANKS, ($42 | MIRRORING), 0, 0, 0, 0, 0, 0, 0, 0, 0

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

NUM_BANDS   = 12
NUM_RIVALS  = 2

SPR_CURSOR  = $AF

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
px_lo:         .res 1           ; player car screen X (48..192)
px_hi:         .res 1
py:            .res 1           ; player car Y (188)
road_spd:      .res 1           ; 0..64 speed
road_z_sub:    .res 1           ; fractional forward accumulator
road_dist:     .res 1           ; lap progress (0..239 -> lap complete)
road_lap:      .res 1           ; current lap (1..TOTAL_LAPS)
road_phase:    .res 1           ; palette cycle toggle (0/1)
road_curve:    .res 1           ; signed curve (-4..+4)
irq_active:    .res 1           ; 1 when road scanline IRQs enabled
irq_band:      .res 1           ; current raster band 0..11
irq_count:     .res 1           ; telemetry counter incremented inside IRQ
level:         .res 1
next_state:    .res 1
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
hud_dirty:     .res 1
dmc_played:    .res 1
score:         .res 4
hiscore:       .res 4

.segment "OAM"
oam: .res 256

.segment "BSS"
band_scroll: .res NUM_BANDS     ; per-band PPUSCROLL X for MMC3 scanline IRQ
riv_z:       .res NUM_RIVALS    ; rival distance (0=far horizon .. 255=near)
riv_lane:    .res NUM_RIVALS    ; signed lane offset (-32..+32)
riv_idx:     .res 1
hud_buf:     .res 32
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
    jsr mmc3_init
    jsr sram_load
    ; Map MMC3 Bank 1 BG ($0800-$0FFF -> R1=10 for road tiles $C0..$C4)
    ; and Bank 1 SPR ($1800-$1BFF -> R4=14 for 3 depth-scaled car tiers $80/$84/$88)
    lda #10
    jsr mmc3_chr_bg1
    lda #14
    jsr mmc3_chr_spr_lo
    jsr silence_apu
    lda #0
    jsr load_level_palette
    lda #$88                    ; NMI on, BG $0000, SPR $1000 (clean MMC3 A12 clocking)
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
    sta irq_active
    jsr mmc3_dis_irq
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
    sta irq_active
    jmp @done
@not_pause:
    cmp #ST_CUTSCENE
    bne @not_cut
    jsr cutscene_tick
    jmp @done
@not_cut:
    cmp #ST_TITLE
    bne @not_title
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

; ---------------------------------------------------------------- NMI & MMC3 Scanline IRQ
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
    ; NMI palette cycling for pseudo-3D road motion (swaps grass & rumble stripe colors)
    lda irq_active
    beq @no_pal
    lda PPUSTATUS
    lda #$3F
    sta PPUADDR
    lda #$01
    sta PPUADDR
    lda road_phase
    and #$01
    beq @ph0
    lda #$1A                    ; darker grass band
    sta PPUDATA
    lda #$00                    ; asphalt gray
    sta PPUDATA
    lda #$30                    ; white rumble stripe
    sta PPUDATA
    jmp @no_pal
@ph0:
    lda #$2A                    ; lighter grass band
    sta PPUDATA
    lda #$00                    ; asphalt gray
    sta PPUDATA
    lda #$16                    ; red rumble stripe
    sta PPUDATA
@no_pal:
    ; Reset sky/HUD scroll to (0, 0)
    lda PPUSTATUS
    lda #0
    sta PPUSCROLL
    sta PPUSCROLL
    lda ctrl_sh
    sta PPUCTRL
    lda mask_sh
    sta PPUMASK
    ; Arm MMC3 scanline IRQ at horizon (scanline 96) during ST_PLAY
    lda irq_active
    beq @no_irq
    lda #0
    sta irq_band
    lda #95
    jsr mmc3_arm_irq
    jmp @nmi_end
@no_irq:
    jsr mmc3_dis_irq
@nmi_end:
    inc frame
    lda #1
    sta frame_done
    pla
    tay
    pla
    tax
    pla
nmi_return:
    rti

; Real MMC3 scanline IRQ handler: bends road horizontally per 8-scanline perspective band
irq:
    pha
    txa
    pha
    sta MMC3_IRQ_DIS            ; acknowledge current IRQ
    lda irq_count
    cmp #$FF
    beq @no_ic
    inc irq_count
@no_ic:
    ldx irq_band
    cpx #NUM_BANDS
    bcs @irq_done
    ; Rewrite fine/coarse X scroll for this road band
    lda band_scroll,x
    sta PPUSCROLL
    lda #0
    sta PPUSCROLL
    inx
    stx irq_band
    cpx #NUM_BANDS
    bcs @irq_done
    ; Re-arm scanline counter for next 8-scanline road band
    lda #7
    sta MMC3_IRQ_LATCH
    sta MMC3_IRQ_RELOAD
    sta MMC3_IRQ_EN
@irq_done:
    pla
    tax
    pla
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
    sei
    lda #0
    sta irq_active
    jsr mmc3_dis_irq
    lda #0
    sta mask_sh
    sta PPUMASK
    lda ctrl_sh
    and #$7F
    sta PPUCTRL
    rts

ppu_on:
    bit PPUSTATUS
    lda #0
    sta frame_done
    lda #$1E
    sta mask_sh
    lda ctrl_sh
    sta PPUCTRL
    jsr wait_frame
    cli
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
    ; "SPD xx  DST xxx  STx"
    lda #'S'
    sta hud_buf+2
    lda #'P'
    sta hud_buf+3
    lda #'D'
    sta hud_buf+4
    lda road_spd
    ldx #0
@s10:
    cmp #10
    bcc @sd
    sec
    sbc #10
    inx
    jmp @s10
@sd:
    clc
    adc #$30
    sta hud_buf+7
    txa
    clc
    adc #$30
    sta hud_buf+6
    lda #'D'
    sta hud_buf+11
    lda #'S'
    sta hud_buf+12
    lda #'T'
    sta hud_buf+13
    lda road_dist
    ldx #0
@d100:
    cmp #100
    bcc @d100_done
    sec
    sbc #100
    inx
    jmp @d100
@d100_done:
    pha
    txa
    clc
    adc #$30
    sta hud_buf+15
    pla
    ldx #0
@d10:
    cmp #10
    bcc @d10_done
    sec
    sbc #10
    inx
    jmp @d10
@d10_done:
    clc
    adc #$30
    sta hud_buf+17
    txa
    clc
    adc #$30
    sta hud_buf+16
    lda #'L'
    sta hud_buf+19
    lda road_lap
    clc
    adc #$30
    sta hud_buf+20
    lda #'-'
    sta hud_buf+21
    lda #('0' + TOTAL_LAPS)
    sta hud_buf+22
    lda #'S'
    sta hud_buf+24
    lda #'T'
    sta hud_buf+25
    lda level
    clc
    adc #$31
    sta hud_buf+26
    lda #1
    sta hud_dirty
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
    lda #8
    jsr print_center
    lda STORY_STR
    beq @ns
    lda #<STORY_STR
    sta ptr
    lda #>STORY_STR
    sta ptr+1
    lda #11
    jsr print_center
@ns:
    lda #<STR_SUB
    sta ptr
    lda #>STR_SUB
    sta ptr+1
    lda #16
    jsr print_center
    lda #<STR_PRESS
    sta ptr
    lda #>STR_PRESS
    sta ptr+1
    lda #21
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
    lda #<META_CAR_NEAR
    sta meta_ptr
    lda #>META_CAR_NEAR
    sta meta_ptr+1
    lda #112
    sta meta_x
    lda #104
    sta meta_y
    lda #0
    sta meta_flip
    sta meta_pal
    lda #32
    sta meta_w
    jmp draw_metasprite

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
    sta irq_active
    sta hud_dirty
    jsr mmc3_dis_irq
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

; ---------------------------------------------------------------- highway init & draw
start_level:
    jsr ppu_off
.ifdef MAPPER_4
    jsr sram_save
.endif
    lda level
    jsr load_level_palette
    lda #112
    sta px_lo
    lda #0
    sta px_hi
    lda #188
    sta py
    lda #0
    sta cam_lo
    sta cam_hi
    sta road_spd
    sta road_z_sub
    sta road_dist
    lda #1
    sta road_lap
    lda #0
    sta road_phase
    sta road_curve
    sta irq_count
    sta dmc_played
    ; Spawn 2 depth-scaled traffic rivals at distinct depths
    lda #40
    sta riv_z
    lda #130
    sta riv_z+1
    lda #$F0                    ; -16 lane offset
    sta riv_lane
    lda #$14                    ; +20 lane offset
    sta riv_lane+1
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
    jsr draw_highway
    jsr build_hud_buf
    jsr flush_hud_row
    lda #0
    sta hud_dirty
    jsr compute_road_bands
    lda #ST_PLAY
    sta state
    lda #1
    sta irq_active
    jsr draw_sprites
    jmp ppu_on

; Draw sky (rows 0..10), mountain horizon (row 11), and perspective trapezoid highway (rows 12..29)
; Centered across the NT0 ($2000) / NT1 ($2400) horizontal seam so scroll X = 128 + bend (92..164)
; renders full green grass edge-to-edge on BOTH left and right curves without wrapping!
draw_highway:
    lda #0
    jsr clear_nt
    ; Clear NT1 ($2400..$27BF)
    lda PPUSTATUS
    lda #$24
    sta PPUADDR
    lda #$00
    sta PPUADDR
    ldy #4
    ldx #0
    lda #0
@c1:
    sta PPUDATA
    inx
    bne @c1
    dey
    bne @c1
    ; Horizon mountains on row 11 in BOTH NT0 ($2160) and NT1 ($2560)
    lda PPUSTATUS
    lda #$21
    sta PPUADDR
    lda #$60
    sta PPUADDR
    ldx #32
    lda #$C4
@mh0:
    sta PPUDATA
    dex
    bne @mh0
    lda PPUSTATUS
    lda #$25
    sta PPUADDR
    lda #$60
    sta PPUADDR
    ldx #32
    lda #$C4
@mh1:
    sta PPUDATA
    dex
    bne @mh1
    ; Road rows 12..29: half_road = 3 + (row_off / 2) = 3..11
    ldy #0                      ; row_off = 0..17 (screen row = 12 + row_off)
@rr:
    sty tmp+3
    lda tmp+3
    lsr
    clc
    adc #3
    sta tmp+2                   ; half_road = 3..11
    ; Compute NT0 row address ($2000 + (12 + row_off) * 32)
    lda tmp+3
    clc
    adc #12
    sta tmp+1
    lsr
    lsr
    lsr
    ora #$20
    sta ptr+1
    lda tmp+1
    asl
    asl
    asl
    asl
    asl
    sta ptr
    ; --- Write NT0 left half of highway (32 tiles total) ---
    lda PPUSTATUS
    lda ptr+1
    sta PPUADDR
    lda ptr
    sta PPUADDR
    ; Left grass: 31 - half_road tiles
    lda #31
    sec
    sbc tmp+2
    tax
    lda #$C0
@lg:
    sta PPUDATA
    dex
    bne @lg
    ; Left rumble strip ($C2)
    lda #$C2
    sta PPUDATA
    ; Left asphalt: half_road - 1 tiles, then dashed center line ($C3) on col 31
    ldx tmp+2
    dex
    lda #$C1
@la:
    sta PPUDATA
    dex
    bne @la
    lda #$C3
    sta PPUDATA
    ; --- Write NT1 right half of highway (32 tiles total) ---
    lda PPUSTATUS
    lda ptr+1
    ora #$04                    ; $20xx -> $24xx
    sta PPUADDR
    lda ptr
    sta PPUADDR
    ; Right asphalt: half_road tiles
    ldx tmp+2
    lda #$C1
@ra:
    sta PPUDATA
    dex
    bne @ra
    ; Right rumble strip ($C2)
    lda #$C2
    sta PPUDATA
    ; Right grass: 31 - half_road tiles
    lda #31
    sec
    sbc tmp+2
    tax
    lda #$C0
@rg:
    sta PPUDATA
    dex
    bne @rg
    ldy tmp+3
    iny
    cpy #18
    beq @rr_done
    jmp @rr
@rr_done:
    ; Attribute tables for BOTH NT0 ($23C0) and NT1 ($27C0):
    ; rows 0..2 (24 bytes) -> BG3 white HUD/sky ($FF), rows 3..7 (40 bytes) -> BG0 cycling road ($00)
    lda #$23
    jsr fill_hw_attr
    lda #$27
fill_hw_attr:
    pha
    lda PPUSTATUS
    pla
    sta PPUADDR
    lda #$C0
    sta PPUADDR
    ldx #24
    lda #$FF
@ah:
    sta PPUDATA
    dex
    bne @ah
    ldx #40
    lda #$00
@ar:
    sta PPUDATA
    dex
    bne @ar
    rts

; ---------------------------------------------------------------- gameplay update
play_frame:
    ; Accelerate / brake / turbo boost
    lda joy1_cur
    and #PAD_A
    beq @chk_b
    lda road_spd
    cmp #56
    bcs @chk_dmc
    clc
    adc #2
    sta road_spd
@chk_dmc:
    ; Play DMC engine/horn sample once when revving up
    lda dmc_played
    bne @steer
    lda #1
    sta dmc_played
    lda #1
    jsr play_dmc
    jmp @steer
@chk_b:
    lda joy1_cur
    and #PAD_B
    beq @coast
    lda road_spd
    cmp #4
    bcc @zspd
    sec
    sbc #4
    sta road_spd
    jmp @steer
@coast:
    lda road_spd
    beq @steer
    dec road_spd
    jmp @steer
@zspd:
    lda #0
    sta road_spd
@steer:
    ; Steer player car left/right
    lda joy1_cur
    and #PAD_R
    beq @st_l
    lda px_lo
    cmp #184
    bcs @adv_road
    clc
    adc #2
    sta px_lo
    jmp @adv_road
@st_l:
    lda joy1_cur
    and #PAD_L
    beq @adv_road
    lda px_lo
    cmp #40
    bcc @adv_road
    sec
    sbc #2
    sta px_lo
@adv_road:
    ; Advance forward distance & NMI palette cycle phase from road_spd
    lda road_spd
    beq @curve
    clc
    adc road_z_sub
    sta road_z_sub
    bcc @curve
    inc road_phase
    inc road_dist
    lda road_dist
    cmp #240
    bcc @curve
    lda #0
    sta road_dist
    inc road_lap
    lda road_lap
    cmp #(TOTAL_LAPS + 1)
    bcc @curve
    jmp reach_exit
@curve:
    ; Stage curvature table indexed by road_dist >> 4 (0..15)
    lda road_dist
    lsr
    lsr
    lsr
    lsr
    tax
    lda CURVE_SEQ,x
    sta road_curve
    ; Drift player slightly opposite to road curve when moving fast
    lda road_spd
    cmp #24
    bcc @bands
    lda frame
    and #$03
    bne @bands
    lda px_lo
    sec
    sbc road_curve
    cmp #40
    bcc @bands
    cmp #184
    bcs @bands
    sta px_lo
@bands:
    jsr compute_road_bands
    jsr update_rivals
    lda frame
    and #$07
    bne @drw
    jsr build_hud_buf
@drw:
    jmp draw_sprites

; Fill 12-band perspective PPUSCROLL X table for MMC3 scanline IRQs
compute_road_bands:
    ldx #0
@bl:
    ; Bend = (12 - band) * road_curve (strongest near horizon, 1x at bottom band)
    lda #12
    sec
    sbc BAND_IDX,x
    sta tmp                     ; weight 1..12
    lda #0
    sta tmp+1
    lda road_curve
    beq @store
    bpl @pos
    eor #$FF
    clc
    adc #1
    sta tmp+2
@nloop:
    lda tmp+1
    sec
    sbc tmp
    sta tmp+1
    dec tmp+2
    bne @nloop
    jmp @store
@pos:
    sta tmp+2
@ploop:
    lda tmp+1
    clc
    adc tmp
    sta tmp+1
    dec tmp+2
    bne @ploop
@store:
    lda tmp+1
    clc
    adc #128                    ; center around $80 across NT0/NT1 seam (range 92..164)
    sta band_scroll,x
    inx
    cpx #NUM_BANDS
    bne @bl
    rts

update_rivals:
    ldx #0
@rl:
    stx riv_idx
    ; Relative approach speed based on player road_spd
    lda road_spd
    lsr
    lsr
    lsr
    clc
    adc #1
    clc
    adc riv_z,x
    bcc @z_ok
    ; Passed player: respawn at horizon with alternating lane
    lda #8
    sta riv_z,x
    lda riv_lane,x
    eor #$FF
    clc
    adc #1
    sta riv_lane,x
    ldx #3
    jsr add_score
    ldx riv_idx
    jmp @rn
@z_ok:
    sta riv_z,x
    ; Check collision when rival is near player (riv_z >= 210)
    cmp #210
    bcc @rn
    lda #112
    clc
    adc riv_lane,x
    sec
    sbc px_lo
    bpl @dp
    eor #$FF
    clc
    adc #1
@dp:
    cmp #24
    bcs @rn
    ; Bump rival: slow down & play DMC impact sample
.ifdef TRAFFIC_STOP
    lda #0
.else
    lda road_spd
    lsr
.endif
    sta road_spd
    lda #16
    sta riv_z,x
    lda #0
    jsr play_dmc
    ldx riv_idx
@rn:
    inx
    cpx #NUM_RIVALS
    bne @rl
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
    lda #2
    jsr play_dmc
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

; ---------------------------------------------------------------- OAM rendering (3 depth-scaled car tiers)
draw_sprites:
    jsr hide_sprites
    lda #0
    sta oam_i
    ; Draw player car (Near 32x16 tier at Y=188)
    lda #<META_CAR_NEAR
    sta meta_ptr
    lda #>META_CAR_NEAR
    sta meta_ptr+1
    lda px_lo
    sta meta_x
    lda py
    sta meta_y
    lda #0
    sta meta_flip
    sta meta_pal
    lda #32
    sta meta_w
    jsr draw_metasprite

    ; Draw 2 rival cars using depth-scaled tiers (Far 8x8, Mid 16x16, Near 32x16)
    inc ent_rot
    lda ent_rot
    and #$01
    sta riv_idx
    ldy #NUM_RIVALS
@rl:
    tya
    pha
    ldx riv_idx
    ; Screen Y = 100 + (riv_z * 3 / 8) -> 100..195
    lda riv_z,x
    lsr
    lsr
    sta tmp
    lsr
    clc
    adc tmp
    clc
    adc #100
    sta meta_y
    ; Screen X = 120 + riv_lane + (128 - band_scroll[band]) so rivals follow the curved road
    lda riv_z,x
    lsr
    lsr
    lsr
    lsr
    cmp #NUM_BANDS
    bcc @bok
    lda #(NUM_BANDS - 1)
@bok:
    tay
    lda #128
    sec
    sbc band_scroll,y           ; signed road shift at rival depth (-36..+36)
    clc
    adc #120
    clc
    adc riv_lane,x
    cmp #24
    bcs @rx_lo
    lda #24
@rx_lo:
    cmp #216
    bcc @rx_ok
    lda #216
@rx_ok:
    sta meta_x
    lda #1                      ; rival sprite palette 1
    sta meta_pal
    lda #0
    sta meta_flip
    ; Select sprite size tier from riv_z
    lda riv_z,x
    cmp #75
    bcc @far
    cmp #155
    bcc @mid
    lda #<META_CAR_NEAR
    sta meta_ptr
    lda #>META_CAR_NEAR
    sta meta_ptr+1
    lda #32
    sta meta_w
    jmp @dr
@mid:
    lda #<META_CAR_MID
    sta meta_ptr
    lda #>META_CAR_MID
    sta meta_ptr+1
    lda #16
    sta meta_w
    jmp @dr
@far:
    lda #<META_CAR_FAR
    sta meta_ptr
    lda #>META_CAR_FAR
    sta meta_ptr+1
    lda #8
    sta meta_w
@dr:
    jsr draw_metasprite
    lda riv_idx
    eor #1
    sta riv_idx
    pla
    tay
    dey
    beq @rl_done
    jmp @rl
@rl_done:
    rts

; ---------------------------------------------------------------- APU music driver
silence_apu:
    lda #$30
    sta $4000
    sta $4004
    sta $400C
    lda #0
    sta $4008
    rts

update_audio:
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
STR_SUB:      .byte "MMC3 SCANLINE HIGHWAY", 0
STR_CLEAR:    .byte "CHECKPOINT CLEAR!", 0
STR_CONGRATS: .byte "HIGHWAY CHAMPION!", 0
STR_CREDITS:  .byte "MADE WITH MAKENES", 0

BAND_IDX:  .byte 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11
CURVE_SEQ: .byte 0, 1, 2, 3, 2, 0, $FE, $FD, $FE, 0, 2, 3, 1, $FF, $FE, 0

; 3 Depth-Scaled Car Sprite Tiers from MMC3 Bank 1 CHR ($80 far, $84..$87 mid, $88..$8F near)
META_CAR_FAR:
    .byte 0, 0, $80, 0
    .byte $80

META_CAR_MID:
    .byte 0, 0, $84, 0
    .byte 8, 0, $85, 0
    .byte 0, 8, $86, 0
    .byte 8, 8, $87, 0
    .byte $80

META_CAR_NEAR:
    .byte  0, 0, $88, 0
    .byte  8, 0, $89, 0
    .byte 16, 0, $8C, 0
    .byte 24, 0, $8D, 0
    .byte  0, 8, $8A, 0
    .byte  8, 8, $8B, 0
    .byte 16, 8, $8E, 0
    .byte 24, 8, $8F, 0
    .byte $80

.include "data.inc"

.segment "VECTORS"
    .addr nmi, reset, irq

.segment "CHARS"
    .incbin "chr.bin"

