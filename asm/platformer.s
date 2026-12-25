; NES Forge - upgraded platformer engine (NROM or UNROM 512 / mapper 30, ca65)
; Features: momentum/accel + B sprint/star-bolt, coyote time + jump buffer, Start pause,
; 3-frame jump pose, bidirectional column-streaming camera, flying + walker enemies,
; forgiving stomp + invuln + death hop, per-level palettes, HUD stage indicator,
; 2-channel chiptune BGM (pulse1 + triangle bass) + victory/defeat jingles.

.include "config.inc"           ; MIRRORING, NUM_LEVELS, optionally PRG_BANKS

.segment "HEADER"
.ifdef MAPPER_30
    .byte "NES", $1A, PRG_BANKS, 0, ($E0 | MIRRORING), $18, 0, 0, 0, $09, 0, 0, 0, 0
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

PAD_A     = $80
PAD_B     = $40
PAD_START = $10
PAD_L     = $02
PAD_R     = $01

ST_TITLE = 0
ST_PLAY  = 1
ST_DYING = 2
ST_MSG   = 3
ST_PAUSE = 4

MAX_ENT   = 6
GRAV      = $50
GRAV_HOLD = $28

SPR_PLAYER   = $80
SPR_PLAYER_B = $84
SPR_PLAYER_J = $9C
SPR_ENEMY    = $88
SPR_ENEMY_B  = $8C
SPR_FLYER    = $94
SPR_FLYER_B  = $98
SPR_HEART    = $90
SPR_BOLT     = $91
SPR_DASH     = $2D

SFX_JUMP    = 0
SFX_COLLECT = 1
SFX_STOMP   = 2
SFX_DIE     = 3
SFX_WIN     = 4
SFX_SHOT    = 5

.segment "ZEROPAGE"
frame_done:    .res 1
frame:         .res 1
lag_count:     .res 1
state:         .res 1
pad:           .res 1
pad_prev:      .res 1
pad_new:       .res 1
ctrl_sh:       .res 1
mask_sh:       .res 1
nmi_tmp:       .res 1
tmp:           .res 4
ptr:           .res 2
ent_ptr:       .res 2
msg_ptr:       .res 2
cam_lo:        .res 1
cam_hi:        .res 1
maxcam_lo:     .res 1
maxcam_hi:     .res 1
level_cols:    .res 1
next_col:      .res 1
stream_col:    .res 1
max_spawn_col: .res 1
spawn_idx:     .res 1
px_sub:        .res 1
px_lo:         .res 1
px_hi:         .res 1
py_sub:        .res 1
py:            .res 1
vx_lo:         .res 1
vx_hi:         .res 1
vy_lo:         .res 1
vy_hi:         .res 1
on_ground:     .res 1
coyote:        .res 1
jump_buf:      .res 1
invuln:        .res 1
facing:        .res 1
moving:        .res 1
old_feet:      .res 1
lives:         .res 1
level:         .res 1
timer:         .res 1
next_state:    .res 1
bolt_alive:    .res 1
bolt_xlo:      .res 1
bolt_xhi:      .res 1
bolt_y:        .res 1
bolt_dir:      .res 1
bolt_t:        .res 1
shot_cd:       .res 1
qx_lo:         .res 1
qx_hi:         .res 1
qy:            .res 1
q_col:         .res 1
q_row:         .res 1
oam_i:         .res 1
ent_i:         .res 1
ent_rot:       .res 1
ent_cnt:       .res 1
sfx_t:         .res 1
sfx_p1_t:      .res 1
sfx_p2_t:      .res 1
sfx_noise_t:   .res 1
mus_idx:       .res 1
mus_t:         .res 1
jingle_mode:   .res 1           ; 0 = off, 1 = win, 2 = die
jingle_idx:    .res 1
score:         .res 4           ; decimal digits, [0] = thousands

.segment "OAM"
oam: .res 256

.segment "BSS"
col_flag: .res 1
col_hi:   .res 1
col_lo:   .res 1
attr_hi:  .res 1
attr_lo:  .res 1
col_l:    .res 30
col_r:    .res 30
attr_buf: .res 8
mtA:      .res 16
mtB:      .res 16
patch_n:  .res 1
patch_hi: .res 8
patch_lo: .res 8
patch_t:  .res 8
e_alive:  .res MAX_ENT
e_xlo:    .res MAX_ENT
e_xhi:    .res MAX_ENT
e_y:      .res MAX_ENT
e_dir:    .res MAX_ENT
e_type:   .res MAX_ENT          ; $00 = walker, $80 = flyer
e_base_y: .res MAX_ENT
str_buf:  .res 12

.segment "LEVEL"
level_ram: .res 1024            ; 128 columns x 8 bytes, 2 metatiles per byte

.segment "CODE"

; ---------------------------------------------------------------- reset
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
.ifdef MAPPER_30
    jsr upload_chr_ram
.endif
    jsr silence_apu
    lda #0
    jsr load_level_palette
    lda #$88                    ; NMI on, BG $0000, sprites $1000
    sta ctrl_sh
    jsr goto_title
main_loop:
    jsr read_pad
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
    jmp @done
@not_play:
    cmp #ST_PAUSE
    bne @not_pause
    lda pad_new
    and #PAD_START
    beq @done
    lda #ST_PLAY
    sta state
    jmp @done
@not_pause:
    cmp #ST_DYING
    bne @not_die
    jsr dying_frame
    jmp @done
@not_die:
    cmp #ST_TITLE
    bne @wait_msg
    jsr draw_title_sprite
@wait_msg:
    lda pad_new
    and #PAD_START
    beq @done
    jsr start_pressed
@done:
    jsr update_audio
    jsr wait_frame
    jmp main_loop

.ifdef MAPPER_30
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
@c:
    lda (ptr),y
    sta PPUDATA
    iny
    bne @c
    inc ptr+1
    dex
    bne @c
    rts
.endif

; ---------------------------------------------------------------- NMI
nmi:
    pha
    txa
    pha
    tya
    pha
    lda frame_done
    beq @lag
    lda mask_sh
    beq @noppu
    lda #0
    sta OAMADDR
    lda #>oam
    sta OAMDMA
    jsr flush_vram
    jsr set_scroll
    lda mask_sh
    sta PPUMASK
@noppu:
    lda #0
    sta frame_done
    inc frame
    jmp @out
@lag:
    inc lag_count
@out:
    pla
    tay
    pla
    tax
    pla
irq:
    rti

; flush column + attribute + patch buffers (vblank or rendering off)
flush_vram:
    lda col_flag
    beq @patches
    lda ctrl_sh
    ldx mask_sh
    bne @nmi_on1
    and #$7F
@nmi_on1:
    ora #$04                    ; +32 increment
    sta PPUCTRL
    lda col_hi
    sta PPUADDR
    lda col_lo
    sta PPUADDR
    ldx #0
@l1:
    lda col_l,x
    sta PPUDATA
    inx
    cpx #30
    bne @l1
    lda col_hi
    sta PPUADDR
    ldx col_lo
    inx
    stx PPUADDR
    ldx #0
@l2:
    lda col_r,x
    sta PPUDATA
    inx
    cpx #30
    bne @l2
    lda ctrl_sh
    ldx mask_sh
    bne @nmi_on2
    and #$7F
@nmi_on2:
    sta PPUCTRL
    lda attr_lo
    sta nmi_tmp
    ldx #0
@l3:
    lda attr_hi
    sta PPUADDR
    lda nmi_tmp
    sta PPUADDR
    lda attr_buf,x
    sta PPUDATA
    lda nmi_tmp
    clc
    adc #8
    sta nmi_tmp
    inx
    cpx #8
    bne @l3
    lda #0
    sta col_flag
@patches:
    ldx #0
@p:
    cpx patch_n
    beq @pdone
    lda patch_hi,x
    sta PPUADDR
    lda patch_lo,x
    sta PPUADDR
    lda patch_t,x
    sta PPUDATA
    inx
    bne @p
@pdone:
    lda #0
    sta patch_n
    rts

set_scroll:
    lda PPUSTATUS
    lda cam_lo
    sta PPUSCROLL
    lda #0
    sta PPUSCROLL
    lda cam_hi
    and #1
    ora ctrl_sh
    ldx mask_sh
    bne @s1
    and #$7F
@s1:
    sta PPUCTRL
    rts

; ---------------------------------------------------------------- PPU helpers
wait_frame:
    lda #1
    sta frame_done
@w:
    lda frame_done
    bne @w
    rts

ppu_off:
    lda mask_sh
    beq @off
    jsr wait_frame
@off:
    lda #0
    sta mask_sh
    sta PPUMASK
    lda ctrl_sh
    and #$7F
    sta PPUCTRL
    rts

ppu_on:
    bit PPUSTATUS
@v:
    bit PPUSTATUS
    bpl @v
    lda #$1E
    sta mask_sh
    sta PPUMASK
    jmp set_scroll

hide_sprites:
    lda #$FF
    ldx #0
@l:
    sta oam,x
    inx
    bne @l
    rts

; A = level index -> loads 32-byte palette from LVL_PAL table
load_level_palette:
    tax
    lda LVL_PAL_LO,x
    sta ptr
    lda LVL_PAL_HI,x
    sta ptr+1
    lda PPUSTATUS
    lda #$3F
    sta PPUADDR
    lda #0
    sta PPUADDR
    ldy #0
@l:
    lda (ptr),y
    sta PPUDATA
    iny
    cpy #32
    bne @l
    rts

; A = attribute fill value; clears both nametables
clear_nt:
    sta tmp
    lda PPUSTATUS
    lda #$20
    sta PPUADDR
    lda #0
    sta PPUADDR
    ldy #8
    ldx #0
@l:
    sta PPUDATA
    inx
    bne @l
    dey
    bne @l
    lda #$23
    sta PPUADDR
    lda #$C0
    sta PPUADDR
    ldx #64
    lda tmp
@a:
    sta PPUDATA
    dex
    bne @a
    rts

; A = metatile id, tmp = tile_x (even), tmp+1 = tile_y (even) -> draws 2x2 on NT0
draw_mt_nt0:
    tax
    lda tmp+1
    lsr
    lsr
    lsr
    ora #$20
    sta tmp+2
    lda tmp+1
    asl
    asl
    asl
    asl
    asl
    ora tmp
    sta tmp+3
    lda PPUSTATUS
    lda tmp+2
    sta PPUADDR
    lda tmp+3
    sta PPUADDR
    lda MT_TL,x
    sta PPUDATA
    lda MT_TR,x
    sta PPUDATA
    lda tmp+3
    clc
    adc #32
    sta tmp+3
    lda tmp+2
    adc #0
    sta PPUADDR
    lda tmp+3
    sta PPUADDR
    lda MT_BL,x
    sta PPUDATA
    lda MT_BR,x
    sta PPUDATA
    rts

; ptr = zero-terminated string, A = row; prints centered on nametable 0
print_center:
    sta tmp
    ldy #0
@len:
    lda (ptr),y
    beq @got
    iny
    bne @len
@got:
    sty tmp+1
    lda #32
    sec
    sbc tmp+1
    lsr
    sta tmp+2
    lda PPUSTATUS
    lda tmp
    lsr
    lsr
    lsr
    ora #$20
    sta PPUADDR
    lda tmp
    asl
    asl
    asl
    asl
    asl
    ora tmp+2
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

read_pad:
    lda pad
    sta pad_prev
    lda #1
    sta JOY1
    sta pad
    lsr a
    sta JOY1
@l:
    lda JOY1
    lsr a
    rol pad
    bcc @l
    lda pad_prev
    eor #$FF
    and pad
    sta pad_new
    rts

; ---------------------------------------------------------------- audio
silence_apu:
    lda #$30
    sta $4000
    sta $4004
    sta $400C
    lda #0
    sta $4008
    rts

; A = sfx id; triggers APU regs and ducks matching BGM channel briefly (clobbers A, X, Y)
play_sfx:
    sta sfx_t
    cmp #SFX_JUMP
    beq @p1
    cmp #SFX_DIE
    beq @p1
    cmp #SFX_COLLECT
    beq @p2
    cmp #SFX_WIN
    beq @p2
    cmp #SFX_SHOT
    beq @p2
    cmp #SFX_STOMP
    beq @ns
    jmp @write
@p1:
    lda #14
    sta sfx_p1_t
    jmp @write
@p2:
    lda #10
    sta sfx_p2_t
    jmp @write
@ns:
    lda #9
    sta sfx_noise_t
@write:
    lda sfx_t
    asl
    asl
    clc
    adc sfx_t
    tax
    ldy SFX_TABLE,x
    lda SFX_TABLE+1,x
    sta $4000,y
    lda SFX_TABLE+2,x
    sta $4001,y
    lda SFX_TABLE+3,x
    sta $4002,y
    lda SFX_TABLE+4,x
    sta $4003,y
    rts

start_jingle:
    sta jingle_mode
    lda #0
    sta jingle_idx
    lda #1
    sta mus_t
    rts

update_audio:
    lda sfx_p1_t
    beq @np1
    dec sfx_p1_t
@np1:
    lda sfx_p2_t
    beq @np2
    dec sfx_p2_t
@np2:
    lda sfx_noise_t
    beq @nn
    dec sfx_noise_t
@nn:
    lda jingle_mode
    beq @bgm
    jmp step_jingle
@bgm:
    lda state
    cmp #ST_PLAY
    beq @play
    rts
@play:
    dec mus_t
    beq @tick
    rts
@tick:
    lda #8
    sta mus_t
    ldx mus_idx
    ; Pulse 1 melody (25% duty)
    lda sfx_p1_t
    bne @harm
    lda BGM_LEAD,x
    beq @m_rest
    tay
    lda #$95
    sta $4000
    lda #$08
    sta $4001
    lda NOTE_LO,y
    sta $4002
    lda NOTE_HI,y
    sta $4003
    jmp @harm
@m_rest:
    lda #$30
    sta $4000
@harm:
    ; Pulse 2 arpeggio harmony (12.5% duty, softer)
    lda sfx_p2_t
    bne @bass
    lda BGM_HARM,x
    beq @h_rest
    tay
    lda #$52
    sta $4004
    lda #$08
    sta $4005
    lda NOTE_LO,y
    sta $4006
    lda NOTE_HI,y
    sta $4007
    jmp @bass
@h_rest:
    lda #$30
    sta $4004
@bass:
    ; Triangle bass
    lda BGM_BASS,x
    beq @b_rest
    tay
    lda #$81
    sta $4008
    lda NOTE_LO,y
    sta $400A
    lda NOTE_HI,y
    sta $400B
    jmp @drum
@b_rest:
    lda #0
    sta $4008
@drum:
    ; Noise drums (0=rest, 1=kick, 2=snare, 3=hat)
    lda sfx_noise_t
    bne @adv
    lda BGM_DRUM,x
    beq @adv
    cmp #1
    beq @kick
    cmp #2
    beq @snare
    lda #$12                    ; hi-hat
    sta $400C
    lda #$01
    sta $400E
    lda #$10
    sta $400F
    jmp @adv
@kick:
    lda #$18                    ; punchy kick
    sta $400C
    lda #$0E
    sta $400E
    lda #$18
    sta $400F
    jmp @adv
@snare:
    lda #$1A                    ; snappy snare
    sta $400C
    lda #$07
    sta $400E
    lda #$20
    sta $400F
@adv:
    inx
    txa
    and #$1F
    sta mus_idx
    rts

step_jingle:
    dec mus_t
    beq @go
    rts
@go:
    lda #0
    sta $4008
    lda #$30
    sta $4000
    sta $400C
    lda jingle_mode
    cmp #1
    beq @win
    lda #9
    sta mus_t
    ldx jingle_idx
    lda JINGLE_DIE,x
    cmp #$FF
    beq @stop
    tay
    lda #$98
    sta $4004
    lda #$08
    sta $4005
    lda NOTE_LO,y
    sta $4006
    lda NOTE_HI,y
    sta $4007
    inc jingle_idx
    rts
@win:
    lda #7
    sta mus_t
    ldx jingle_idx
    lda JINGLE_WIN,x
    cmp #$FF
    beq @stop
    tay
    lda #$98
    sta $4004
    lda #$08
    sta $4005
    lda NOTE_LO,y
    sta $4006
    lda NOTE_HI,y
    sta $4007
    inc jingle_idx
    rts
@stop:
    lda #0
    sta jingle_mode
    lda #$30
    sta $4004
    rts

; ---------------------------------------------------------------- backdrop helper
; Inputs: tmp = metatile col (0..127), tmp+1 = metatile row (0..14)
; Outputs: tmp+2..3? No — returns 4 tile IDs in mt_tl/tr/bl/br scratch (`str_buf+0..3`)
; Uses only A, X, Y and `str_buf` (leaves `ptr`/`tmp` untouched).
compute_sky_tiles:
    lda #0
    sta str_buf
    sta str_buf+1
    sta str_buf+2
    sta str_buf+3
    lda tmp+1
    cmp #7
    bcc @sky
    rts
@sky:
    cmp #3
    bcs @not_up
    jmp @upper
@not_up:
    cmp #6
    bne @not_base
    jmp @base_mist
@not_base:
    ; Rows 3..5: distant mountain peaks, castle spire/battlements, rolling hills
    cmp #3
    beq @r3
    cmp #4
    bne @r5_go
    jmp @r4
@r5_go:
    jmp @r5
@r3:
    lda tmp
    and #7
    cmp #1
    beq @r3_ml
    cmp #2
    beq @r3_mr
    cmp #5
    beq @r3_tw
    rts
@r3_ml:
    lda #$E4
    sta str_buf+2
    lda #$E6
    sta str_buf+3
    rts
@r3_mr:
    lda #$E6
    sta str_buf+2
    lda #$E5
    sta str_buf+3
    rts
@r3_tw:
    lda #$E8
    sta str_buf+2
    lda #$E9
    sta str_buf+3
    rts
@r4:
    lda tmp
    and #7
    cmp #1
    beq @r4_m
    cmp #2
    beq @r4_m
    cmp #4
    beq @r4_bat
    cmp #5
    beq @r4_win
    cmp #6
    beq @r4_bat
    rts
@r4_m:
    lda #$E6
    sta str_buf
    sta str_buf+1
    sta str_buf+2
    sta str_buf+3
    rts
@r4_bat:
    lda #$E8
    sta str_buf
    lda #$E9
    sta str_buf+1
    lda #$EB
    sta str_buf+2
    sta str_buf+3
    rts
@r4_win:
    lda #$EA
    sta str_buf
    lda #$EB
    sta str_buf+1
    sta str_buf+2
    sta str_buf+3
    rts
@r5:
    lda tmp
    and #7
    cmp #1
    beq @r5_ml
    cmp #2
    beq @r5_mr
    cmp #4
    beq @r5_w
    cmp #5
    beq @r4_win
    cmp #6
    beq @r5_w
    ; Rolling hills filling gaps between towers and peaks
    lda #$EC
    sta str_buf+2
    lda #$ED
    sta str_buf+3
    rts
@r5_ml:
    lda #$E6
    sta str_buf
    sta str_buf+1
    sta str_buf+2
    lda #$E7
    sta str_buf+3
    rts
@r5_mr:
    lda #$E6
    sta str_buf
    sta str_buf+1
    lda #$E7
    sta str_buf+2
    lda #$E6
    sta str_buf+3
    rts
@r5_w:
    lda #$EB
    sta str_buf
    sta str_buf+1
    sta str_buf+2
    sta str_buf+3
    rts
@base_mist:
    lda tmp
    and #7
    cmp #1
    beq @bm_arch
    cmp #2
    beq @bm_arch
    lda #$EF
    jmp @bm_fill
@bm_arch:
    lda #$E7
@bm_fill:
    sta str_buf
    sta str_buf+1
    lda #$EE
    sta str_buf+2
    sta str_buf+3
    rts
@upper:
    lda tmp+1
    bne @not_r0
    lda tmp
    and #3
    cmp #1
    bne @u_r0b
    lda #$E0
    sta str_buf+1
    rts
@u_r0b:
    cmp #3
    bne @u_done
    lda #$E1
    sta str_buf
@u_done:
    rts
@not_r0:
    cmp #1
    bne @r2_stars
    lda tmp
    and #7
    beq @cld_l
    cmp #1
    beq @cld_r
    cmp #4
    beq @r1_st
    rts
@cld_l:
    lda #$E2
    sta str_buf
    lda #$E3
    sta str_buf+1
    rts
@cld_r:
    lda #$E0
    sta str_buf+2
    rts
@r1_st:
    lda #$E0
    sta str_buf+1
    rts
@r2_stars:
    lda tmp
    and #3
    cmp #2
    bne @u_done2
    lda #$E0
    sta str_buf
@u_done2:
    rts

; ---------------------------------------------------------------- screens
goto_title:
    jsr ppu_off
    lda #0
    jsr load_level_palette
    lda #$FF                    ; BG3 sky backdrop across entire title screen
    jsr clear_nt
    jsr silence_apu
    lda #0
    sta jingle_mode
    ; Draw procedural castle/mountain horizon across metatile rows 0..6 (tile rows 0..13)
    lda #0
    sta tmp+1
@bg_r:
    lda #0
    sta tmp
@bg_c:
    jsr compute_sky_tiles
    lda tmp+1
    asl
    lsr
    lsr
    lsr
    ora #$20
    sta tmp+2
    lda tmp+1
    asl
    asl
    asl
    asl
    asl
    asl
    sta tmp+3
    lda tmp
    asl
    ora tmp+3
    sta tmp+3
    lda PPUSTATUS
    lda tmp+2
    sta PPUADDR
    lda tmp+3
    sta PPUADDR
    lda str_buf
    sta PPUDATA
    lda str_buf+1
    sta PPUDATA
    lda tmp+3
    clc
    adc #32
    sta tmp+3
    lda tmp+2
    adc #0
    sta PPUADDR
    lda tmp+3
    sta PPUADDR
    lda str_buf+2
    sta PPUDATA
    lda str_buf+3
    sta PPUDATA
    inc tmp
    lda tmp
    cmp #16
    bne @bg_c
    inc tmp+1
    lda tmp+1
    cmp #7
    bne @bg_r
    ; Draw decorative castle floor across tile rows 24..29 (BG0 palette)
    lda #0
    sta tmp
@flr:
    lda #24
    sta tmp+1
    lda #1
    jsr draw_mt_nt0
    lda #26
    sta tmp+1
    lda #2
    jsr draw_mt_nt0
    lda #28
    sta tmp+1
    lda #2
    jsr draw_mt_nt0
    inc tmp
    inc tmp
    lda tmp
    cmp #32
    bne @flr
    ; Clear bottom attribute rows ($23F0..$23FF) to BG0 for terrain floor
    lda PPUSTATUS
    lda #$23
    sta PPUADDR
    lda #$F0
    sta PPUADDR
    ldx #16
    lda #0
@fattr:
    sta PPUDATA
    dex
    bne @fattr
    ; Moons (metatile 8, BG3) and stars (metatile 6, BG2) positioned in open sky
    lda #4
    sta tmp
    lda #4
    sta tmp+1
    lda #8
    jsr draw_mt_nt0
    lda #26
    sta tmp
    lda #4
    sta tmp+1
    lda #8
    jsr draw_mt_nt0
    lda #4
    sta tmp
    lda #16
    sta tmp+1
    lda #6
    jsr draw_mt_nt0
    lda #26
    sta tmp
    lda #16
    sta tmp+1
    lda #6
    jsr draw_mt_nt0
    ; Star attributes -> BG2 ($AA) at tile cols 4..7 ($23E1) and 24..27 ($23E6)
    lda PPUSTATUS
    lda #$23
    sta PPUADDR
    lda #$E1
    sta PPUADDR
    lda #$AA
    sta PPUDATA
    lda #$23
    sta PPUADDR
    lda #$E6
    sta PPUADDR
    lda #$AA
    sta PPUDATA
    lda #<TITLE_STR
    sta ptr
    lda #>TITLE_STR
    sta ptr+1
    lda #5
    jsr print_center
    lda #<STR_PRESS
    sta ptr
    lda #>STR_PRESS
    sta ptr+1
    lda #17
    jsr print_center
    lda #ST_TITLE
    sta state
    jsr screen_common
    jmp draw_title_sprite

draw_title_sprite:
    jsr hide_sprites
    lda #0
    sta oam_i
    lda #120
    sta tmp
    lda #176
    sta tmp+1
    lda #SPR_PLAYER
    ldx frame
    txa
    and #16
    beq @f0
    lda #SPR_PLAYER_B
    jmp @go
@f0:
    lda #SPR_PLAYER
@go:
    sta tmp+2
    lda #0
    sta tmp+3
    jmp draw16

; msg_ptr + next_state set by caller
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
    ldx #0
@c:
    lda STR_SCORE,x
    sta str_buf,x
    inx
    cpx #6
    bne @c
    ldy #0
@d:
    lda score,y
    clc
    adc #$30
    sta str_buf,x
    inx
    iny
    cpy #4
    bne @d
    lda #0
    sta str_buf,x
    lda #<str_buf
    sta ptr
    lda #>str_buf
    sta ptr+1
    lda #15
    jsr print_center
    lda #<STR_PRESS
    sta ptr
    lda #>STR_PRESS
    sta ptr+1
    lda #19
    jsr print_center
    lda #ST_MSG
    sta state
screen_common:
    lda #0
    sta cam_lo
    sta cam_hi
    jsr hide_sprites
    jmp ppu_on

start_pressed:
    lda state
    cmp #ST_TITLE
    bne @msg
    lda #3
    sta lives
    lda #0
    sta level
    sta score
    sta score+1
    sta score+2
    sta score+3
    jmp start_level
@msg:
    lda next_state
    beq @title
    jmp start_level
@title:
    jmp goto_title

start_level:
    jsr ppu_off
    lda level
    jsr load_level_palette
    lda #0
    jsr clear_nt
.ifdef MAPPER_30
    ldx level
    lda LVL_BANK,x
    jsr switch_bank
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
@copy:
    lda (ptr),y
    sta (tmp),y
    iny
    bne @copy
    inc ptr+1
    inc tmp+1
    dex
    bne @copy
    ldx level
    lda LVL_COLS,x
    sta level_cols
    lda LVL_MAXCAM_LO,x
    sta maxcam_lo
    lda LVL_MAXCAM_HI,x
    sta maxcam_hi
    lda LVL_ENT_LO,x
    sta ent_ptr
    lda LVL_ENT_HI,x
    sta ent_ptr+1
    lda LVL_START_ROW,x
    asl
    asl
    asl
    asl
    sta py
    lda LVL_START_COL,x
    sta tmp
    asl
    asl
    asl
    asl
    sta px_lo
    lda tmp
    lsr
    lsr
    lsr
    lsr
    sta px_hi
    lda #0
    sta px_sub
    sta py_sub
    sta vx_lo
    sta vx_hi
    sta vy_lo
    sta vy_hi
    sta facing
    sta on_ground
    sta coyote
    sta jump_buf
    sta invuln
    sta moving
    sta bolt_alive
    sta shot_cd
    sta cam_lo
    sta cam_hi
    sta spawn_idx
    sta patch_n
    sta col_flag
    sta mus_idx
    sta jingle_mode
    sta sfx_p1_t
    sta sfx_p2_t
    sta sfx_noise_t
    lda #1
    sta mus_t
    ldx #MAX_ENT-1
    lda #0
@ce:
    sta e_alive,x
    dex
    bpl @ce
    jsr cam_col
    sta stream_col
    sta next_col
    sta max_spawn_col
    lda #17
    sta timer
@draw:
    lda next_col
    cmp level_cols
    bcs @done_draw
    jsr build_column_at
    lda next_col
    sta max_spawn_col
    jsr spawn_check_col
    jsr flush_vram
    inc next_col
    dec timer
    bne @draw
@done_draw:
    lda #ST_PLAY
    sta state
    jsr draw_sprites
    jmp ppu_on

; A = camera column
cam_col:
    lda cam_hi
    asl
    asl
    asl
    asl
    sta tmp
    lda cam_lo
    lsr
    lsr
    lsr
    lsr
    ora tmp
    rts

; ---------------------------------------------------------------- level access
; A = column -> ptr = level_ram + col*8
col_ptr:
    pha
    asl
    asl
    asl
    sta ptr
    pla
    lsr
    lsr
    lsr
    lsr
    lsr
    clc
    adc #>level_ram
    sta ptr+1
    rts

get_mt:
    lda q_col
    jsr col_ptr
    lda q_row
    lsr
    tay
    lda (ptr),y
    bcc @even
    lsr
    lsr
    lsr
    lsr
    rts
@even:
    and #$0F
    rts

clear_mt:
    lda q_col
    jsr col_ptr
    lda q_row
    lsr
    tay
    lda (ptr),y
    bcc @even
    and #$0F
    jmp @store
@even:
    and #$F0
@store:
    sta (ptr),y
    rts

; qx_lo/qx_hi/qy -> A = collision class
class_at:
    lda qy
    cmp #240
    bcs @none
    lsr
    lsr
    lsr
    lsr
    sta q_row
    lda qx_hi
    cmp #8
    bcs @solid
    asl
    asl
    asl
    asl
    sta q_col
    lda qx_lo
    lsr
    lsr
    lsr
    lsr
    ora q_col
    sta q_col
    cmp level_cols
    bcs @solid
    jsr get_mt
    tax
    lda MT_COL,x
    rts
@none:
    lda #0
    rts
@solid:
    lda #1
    rts

; A = column -> mtA (X=0) or mtB (X=16)
fetch_col:
    jsr col_ptr
    ldy #0
@f:
    lda (ptr),y
    and #$0F
    sta mtA,x
    lda (ptr),y
    lsr
    lsr
    lsr
    lsr
    sta mtA+1,x
    inx
    inx
    iny
    cpy #8
    bne @f
    rts

; A = column to buffer for nametable streaming
build_column_at:
    sta tmp+2
    cmp level_cols
    bcc @ok
    rts
@ok:
    and #$10
    lsr
    lsr
    ora #$20
    sta col_hi
    ora #$03
    sta attr_hi
    lda tmp+2
    and #$0F
    asl
    sta col_lo
    lda tmp+2
    and #$0F
    lsr
    ora #$C0
    sta attr_lo
    lda tmp+2
    and #$FE
    ldx #0
    jsr fetch_col
    lda tmp+2
    ora #$01
    ldx #16
    jsr fetch_col
    lda tmp+2
    and #1
    beq @even
    lda #16
@even:
    sta tmp+3
    ldy #0
@t:
    tya
    clc
    adc tmp+3
    tax
    lda mtA,x
    beq @sky_mt
    tax
    sty tmp+1
    tya
    asl
    tay
    lda MT_TL,x
    sta col_l,y
    lda MT_TR,x
    sta col_r,y
    lda MT_BL,x
    sta col_l+1,y
    lda MT_BR,x
    sta col_r+1,y
    jmp @tnext
@sky_mt:
    lda tmp+2
    sta tmp
    sty tmp+1
    jsr compute_sky_tiles
    lda tmp+1
    asl
    tay
    lda str_buf
    sta col_l,y
    lda str_buf+1
    sta col_r,y
    lda str_buf+2
    sta col_l+1,y
    lda str_buf+3
    sta col_r+1,y
@tnext:
    ldy tmp+1
    iny
    cpy #15
    bne @t
    ldy #0
@a:
    tya
    asl
    sta tmp+1
    tax
    lda mtB+1,x
    tax
    lda MT_PAL,x
    asl
    asl
    sta tmp
    ldx tmp+1
    lda mtA+1,x
    tax
    lda MT_PAL,x
    ora tmp
    asl
    asl
    sta tmp
    ldx tmp+1
    lda mtB,x
    tax
    lda MT_PAL,x
    ora tmp
    asl
    asl
    sta tmp
    ldx tmp+1
    lda mtA,x
    tax
    lda MT_PAL,x
    ora tmp
    sta attr_buf,y
    iny
    cpy #8
    bne @a
    lda #1
    sta col_flag
    rts

; A = target column; spawns any entities with col <= A
spawn_check_col:
    sta tmp+2
@loop:
    lda spawn_idx
    asl
    tay
    lda (ent_ptr),y
    cmp #$FF
    beq @r
    cmp tmp+2
    beq @spawn
    bcc @spawn
@r:
    rts
@spawn:
    ldx #0
@f:
    lda e_alive,x
    beq @got
    inx
    cpx #MAX_ENT
    bne @f
    jmp @skip
@got:
    lda (ent_ptr),y
    sta tmp
    asl
    asl
    asl
    asl
    sta e_xlo,x
    lda tmp
    lsr
    lsr
    lsr
    lsr
    sta e_xhi,x
    iny
    lda (ent_ptr),y
    pha
    and #$80
    sta e_type,x
    pla
    and #$0F
    asl
    asl
    asl
    asl
    sta e_y,x
    sta e_base_y,x
    lda #1
    sta e_alive,x
    sta e_dir,x
@skip:
    inc spawn_idx
    jmp @loop

; ---------------------------------------------------------------- gameplay
play_frame:
    lda invuln
    beq @ninv
    dec invuln
@ninv:
    jsr player_move_x
    jsr player_move_y
    lda state
    cmp #ST_PLAY
    bne @r
    jsr player_tiles
    lda state
    cmp #ST_PLAY
    bne @r
    jsr update_bolt
    jsr update_camera
    jsr stream
    jsr update_entities
@r:
    jmp draw_sprites

dying_frame:
    ; Classic NES death hop arc
    lda #GRAV
    clc
    adc vy_lo
    sta vy_lo
    lda vy_hi
    adc #0
    sta vy_hi
    bmi @mv
    cmp #5
    bcc @mv
    lda #5
    sta vy_hi
    lda #0
    sta vy_lo
@mv:
    lda py
    cmp #240
    bcs @wait
    lda py_sub
    clc
    adc vy_lo
    sta py_sub
    lda py
    adc vy_hi
    sta py
@wait:
    dec timer
    bne @draw
    dec lives
    beq @over
    jmp start_level
@over:
    lda #<STR_OVER
    sta msg_ptr
    lda #>STR_OVER
    sta msg_ptr+1
    lda #0
    sta next_state
    jmp show_message
@draw:
    jmp draw_sprites

; A = offset -> qx = px + A
set_qx:
    clc
    adc px_lo
    sta qx_lo
    lda px_hi
    adc #0
    sta qx_hi
    rts

probe_side:
    lda py
    clc
    adc #2
    sta qy
    jsr class_at
    cmp #1
    beq @hit
    lda py
    clc
    adc #13
    sta qy
    jsr class_at
    cmp #1
    beq @hit
    lda #0
    rts
@hit:
    lda #1
    rts

player_move_x:
    lda #0
    sta moving
    ; Choose max speed: $0240 (sprint with B) or $0180 (walk)
    lda pad
    and #PAD_B
    beq @walk
    lda #$40
    sta tmp+2
    lda #$02
    sta tmp+3
    jmp @input
@walk:
    lda #$80
    sta tmp+2
    lda #$01
    sta tmp+3
@input:
    lda pad
    and #PAD_R
    beq @chk_l
    lda #0
    sta facing
    lda #1
    sta moving
    lda #$38
    ldx vx_hi
    bpl @acc_r
    lda #$58                    ; snappy turnaround
@acc_r:
    clc
    adc vx_lo
    sta vx_lo
    lda vx_hi
    adc #0
    sta vx_hi
    bmi @to_int
    cmp tmp+3
    bcc @to_int
    bne @clamp_r
    lda vx_lo
    cmp tmp+2
    bcs @clamp_r
@to_int:
    jmp @integrate
@clamp_r:
    lda tmp+2
    sta vx_lo
    lda tmp+3
    sta vx_hi
    jmp @integrate
@chk_l:
    lda pad
    and #PAD_L
    beq @friction
    lda #1
    sta facing
    sta moving
    lda #$38
    ldx vx_hi
    bmi @acc_l
    lda #$58
@acc_l:
    sta tmp
    lda vx_lo
    sec
    sbc tmp
    sta vx_lo
    lda vx_hi
    sbc #0
    sta vx_hi
    bpl @integrate
    ; Compare vx with -max (negate tmp+3:tmp+2)
    lda #0
    sec
    sbc tmp+2
    sta tmp
    lda #0
    sbc tmp+3
    sta tmp+1
    lda vx_lo
    cmp tmp
    lda vx_hi
    sbc tmp+1
    bcs @integrate
    lda tmp
    sta vx_lo
    lda tmp+1
    sta vx_hi
    jmp @integrate
@friction:
    lda vx_hi
    bmi @fric_neg
    ora vx_lo
    beq @integrate
    lda vx_lo
    sec
    sbc #$38
    sta vx_lo
    lda vx_hi
    sbc #0
    sta vx_hi
    bpl @integrate
    lda #0
    sta vx_lo
    sta vx_hi
    jmp @integrate
@fric_neg:
    lda vx_lo
    clc
    adc #$38
    sta vx_lo
    lda vx_hi
    adc #0
    sta vx_hi
    bmi @integrate
    lda #0
    sta vx_lo
    sta vx_hi
@integrate:
    lda vx_lo
    ora vx_hi
    bne @do_mv
    rts
@do_mv:
    lda #0
    ldx vx_hi
    bpl @sx
    lda #$FF
@sx:
    sta tmp
    lda px_sub
    clc
    adc vx_lo
    sta px_sub
    lda px_lo
    adc vx_hi
    sta px_lo
    lda px_hi
    adc tmp
    sta px_hi
    bpl @chk_wall
    lda #0
    sta px_sub
    sta px_lo
    sta px_hi
    sta vx_lo
    sta vx_hi
    rts
@chk_wall:
    lda vx_hi
    bmi @wall_l
    lda #13
    jsr set_qx
    jsr probe_side
    beq @ok
    lda qx_lo
    and #$F0
    sec
    sbc #14
    sta px_lo
    lda qx_hi
    sbc #0
    sta px_hi
    bpl @zero_x
    lda #0
    sta px_lo
    sta px_hi
    jmp @zero_x
@wall_l:
    lda #2
    jsr set_qx
    jsr probe_side
    beq @ok
    lda qx_lo
    and #$F0
    clc
    adc #14
    sta px_lo
    lda qx_hi
    adc #0
    sta px_hi
@zero_x:
    lda #0
    sta px_sub
    sta vx_lo
    sta vx_hi
@ok:
    rts

; A = class -> carry set if feet should land
land_test:
    cmp #1
    beq @yes
    cmp #2
    bne @no
    lda qy
    and #$F0
    cmp old_feet
    rts
@yes:
    sec
    rts
@no:
    clc
    rts

player_move_y:
    lda on_ground
    beq @dec_coy
    lda #6
    sta coyote
    jmp @chk_buf
@dec_coy:
    lda coyote
    beq @chk_buf
    dec coyote
@chk_buf:
    lda pad_new
    and #PAD_A
    beq @dec_buf
    lda #6
    sta jump_buf
    jmp @try_jump
@dec_buf:
    lda jump_buf
    beq @try_jump
    dec jump_buf
@try_jump:
    lda jump_buf
    beq @nojump
    lda coyote
    beq @nojump
    lda #0
    sta jump_buf
    sta coyote
    sta on_ground
    lda #$80
    sta vy_lo
    lda #$FB
    sta vy_hi
    lda #SFX_JUMP
    jsr play_sfx
@nojump:
    ldx #GRAV
    lda vy_hi
    bpl @g
    lda pad
    and #PAD_A
    beq @g
    ldx #GRAV_HOLD
@g:
    txa
    clc
    adc vy_lo
    sta vy_lo
    lda vy_hi
    adc #0
    sta vy_hi
    bmi @nocl
    cmp #4
    bcc @nocl
    lda #4
    sta vy_hi
    lda #0
    sta vy_lo
@nocl:
    lda py
    clc
    adc #16
    sta old_feet
    lda py_sub
    clc
    adc vy_lo
    sta py_sub
    lda py
    adc vy_hi
    sta py
    ldx vy_hi
    bmi @up
    bcs @pit_die
    cmp #240
    bcc @alive
@pit_die:
    jmp kill_player
@alive:
    lda #0
    sta on_ground
    lda py
    clc
    adc #16
    sta qy
    lda #3
    jsr set_qx
    jsr class_at
    jsr land_test
    bcs @land
    lda #12
    jsr set_qx
    jsr class_at
    jsr land_test
    bcs @land
    rts
@land:
    lda qy
    and #$F0
    sec
    sbc #16
    sta py
    lda #0
    sta py_sub
    sta vy_lo
    sta vy_hi
    lda #1
    sta on_ground
    rts
@up:
    lda py
    cmp #240
    bcc @inside
    lda #0
    sta py
    sta vy_lo
    sta vy_hi
    rts
@inside:
    sta qy
    lda #4
    jsr set_qx
    jsr class_at
    cmp #1
    bne @chk_hr
    lda #11
    jsr set_qx
    jsr class_at
    cmp #1
    beq @bonk
    lda #6
    jsr set_qx
    jsr class_at
    cmp #1
    beq @bonk
    lda px_lo
    clc
    adc #2
    sta px_lo
    lda px_hi
    adc #0
    sta px_hi
    rts
@chk_hr:
    lda #11
    jsr set_qx
    jsr class_at
    cmp #1
    bne @no_bonk
    lda #9
    jsr set_qx
    jsr class_at
    cmp #1
    beq @bonk
    lda px_lo
    sec
    sbc #2
    sta px_lo
    lda px_hi
    sbc #0
    sta px_hi
    bpl @no_bonk
    lda #0
    sta px_lo
    sta px_hi
@no_bonk:
    rts
@bonk:
    lda qy
    and #$F0
    clc
    adc #16
    sta py
    lda #0
    sta py_sub
    sta vy_lo
    sta vy_hi
    rts

; 4-corner generous pickups/exits; inset spike hazard check
player_tiles:
    lda #3
    jsr set_qx
    lda py
    clc
    adc #3
    sta qy
    jsr tile_pickup_exit
    lda state
    cmp #ST_PLAY
    bne @r
    lda #12
    jsr set_qx
    jsr tile_pickup_exit
    lda state
    cmp #ST_PLAY
    bne @r
    lda py
    clc
    adc #13
    sta qy
    jsr tile_pickup_exit
    lda state
    cmp #ST_PLAY
    bne @r
    lda #3
    jsr set_qx
    jsr tile_pickup_exit
    lda state
    cmp #ST_PLAY
    bne @r
    ; Inset spike check (fair hitbox)
    lda invuln
    bne @r
    lda #5
    jsr set_qx
    lda py
    clc
    adc #13
    sta qy
    jsr tile_hazard
    lda state
    cmp #ST_PLAY
    bne @r
    lda #10
    jsr set_qx
    jsr tile_hazard
@r:
    rts

tile_pickup_exit:
    jsr class_at
    cmp #4
    bne @n4
    jmp collect
@n4:
    cmp #5
    bne @n5
    jmp reach_exit
@n5:
    rts

tile_hazard:
    jsr class_at
    cmp #3
    bne @nh
    jmp kill_player
@nh:
    rts

kill_player:
    lda #ST_DYING
    sta state
    lda #75
    sta timer
    lda #0
    sta vy_lo
    sta py_sub
    lda #$FC
    sta vy_hi
    lda #2
    jmp start_jingle

; ---------------------------------------------------------------- star bolt (B)
update_bolt:
    lda shot_cd
    beq @ncd
    dec shot_cd
@ncd:
    lda bolt_alive
    bne @move
    lda shot_cd
    bne @r
    lda pad_new
    and #PAD_B
    beq @r
    lda #1
    sta bolt_alive
    lda #16
    sta shot_cd
    lda #28
    sta bolt_t
    lda facing
    sta bolt_dir
    lda py
    clc
    adc #4
    sta bolt_y
    lda #12
    ldx facing
    beq @bspawn
    lda #0
@bspawn:
    jsr set_qx
    lda qx_lo
    sta bolt_xlo
    lda qx_hi
    sta bolt_xhi
    lda #SFX_SHOT
    jmp play_sfx
@r:
    rts
@move:
    dec bolt_t
    bne @still_alive
    jmp @kill
@still_alive:
    lda bolt_dir
    bne @ml
    lda bolt_xlo
    clc
    adc #3
    sta bolt_xlo
    lda bolt_xhi
    adc #0
    sta bolt_xhi
    jmp @chk_wall
@ml:
    lda bolt_xlo
    sec
    sbc #3
    sta bolt_xlo
    lda bolt_xhi
    sbc #0
    sta bolt_xhi
    bcc @kill
@chk_wall:
    lda bolt_xlo
    clc
    adc #4
    sta qx_lo
    lda bolt_xhi
    adc #0
    sta qx_hi
    lda bolt_y
    clc
    adc #4
    sta qy
    jsr class_at
    cmp #1
    beq @kill
    ; Check bolt vs alive enemies
    ldx #0
@el:
    lda e_alive,x
    beq @en
    lda bolt_xlo
    sec
    sbc e_xlo,x
    sta tmp
    lda bolt_xhi
    sbc e_xhi,x
    sta tmp+1
    lda tmp
    clc
    adc #7
    sta tmp
    lda tmp+1
    adc #0
    bne @en
    lda tmp
    cmp #23
    bcs @en
    lda bolt_y
    sec
    sbc e_y,x
    clc
    adc #7
    cmp #23
    bcs @en
    lda #0
    sta e_alive,x
    sta bolt_alive
    ldx #1
    jsr add_score
    lda #SFX_STOMP
    jmp play_sfx
@en:
    inx
    cpx #MAX_ENT
    bne @el
    rts
@kill:
    lda #0
    sta bolt_alive
    rts

collect:
    jsr clear_mt
    lda patch_n
    cmp #5
    bcs @score
    lda q_col
    sta tmp
    lda q_row
    sta tmp+1
    jsr compute_sky_tiles
    lda q_col
    and #$10
    lsr
    lsr
    ora #$20
    sta tmp
    lda q_row
    lsr
    lsr
    clc
    adc tmp
    sta tmp
    lda q_row
    and #3
    asl
    asl
    asl
    asl
    asl
    asl
    sta tmp+1
    lda q_col
    and #$0F
    asl
    ora tmp+1
    sta tmp+1
    clc
    adc #32
    sta tmp+2
    ldx patch_n
    lda tmp
    sta patch_hi,x
    sta patch_hi+1,x
    sta patch_hi+2,x
    sta patch_hi+3,x
    lda tmp+1
    sta patch_lo,x
    ora #1
    sta patch_lo+1,x
    lda tmp+2
    sta patch_lo+2,x
    ora #1
    sta patch_lo+3,x
    lda str_buf
    sta patch_t,x
    lda str_buf+1
    sta patch_t+1,x
    lda str_buf+2
    sta patch_t+2,x
    lda str_buf+3
    sta patch_t+3,x
    txa
    clc
    adc #4
    sta patch_n
@score:
    ldx #2
    jsr add_score
    lda #SFX_COLLECT
    jmp play_sfx

; X = digit index (0 thousands .. 3 ones)
add_score:
    inc score,x
    lda score,x
    cmp #10
    bcc @d
    lda #0
    sta score,x
    dex
    bpl add_score
    lda #9
    sta score
    sta score+1
    sta score+2
    sta score+3
@d:
    rts

reach_exit:
    lda #1
    jsr start_jingle
    ldx #0
    jsr add_score
    inc level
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
    lda #<STR_WIN
    sta msg_ptr
    lda #>STR_WIN
    sta msg_ptr+1
    lda #0
    sta next_state
    jmp show_message

; Bidirectional camera with 80..112 px deadzone
update_camera:
    lda px_lo
    sec
    sbc cam_lo
    sta tmp
    lda px_hi
    sbc cam_hi
    bne @try_r
    lda tmp
    cmp #113
    bcs @try_r
    cmp #80
    bcc @try_l
    rts
@try_r:
    lda px_lo
    sec
    sbc #112
    sta tmp
    lda px_hi
    sbc #0
    sta tmp+1
    lda maxcam_lo
    cmp tmp
    lda maxcam_hi
    sbc tmp+1
    bcs @set_cam
    lda maxcam_lo
    sta tmp
    lda maxcam_hi
    sta tmp+1
    jmp @set_cam
@try_l:
    lda px_lo
    sec
    sbc #80
    sta tmp
    lda px_hi
    sbc #0
    sta tmp+1
    bcs @set_cam
    lda #0
    sta tmp
    sta tmp+1
@set_cam:
    lda tmp
    sta cam_lo
    lda tmp+1
    sta cam_hi
    rts

stream:
    lda col_flag
    bne @r
    jsr cam_col
    cmp stream_col
    beq @r
    bcs @right
    dec stream_col
    lda stream_col
    jmp build_column_at
@right:
    inc stream_col
    lda stream_col
    clc
    adc #16
    cmp level_cols
    bcs @r
    pha
    jsr build_column_at
    pla
    cmp max_spawn_col
    bcc @r
    beq @r
    sta max_spawn_col
    jmp spawn_check_col
@r:
    rts

; ---------------------------------------------------------------- enemies
update_entities:
    ldx #0
@l:
    lda e_alive,x
    beq @next
    jsr ent_step
    ldx ent_i
@next:
    inx
    cpx #MAX_ENT
    bne @l
    rts

ent_qx:
    ldx ent_i
    ldy #0
    cmp #$80
    bcc @pos
    dey
@pos:
    clc
    adc e_xlo,x
    sta qx_lo
    tya
    adc e_xhi,x
    sta qx_hi
    rts

ent_blocked:
    ldx ent_i
    lda e_y,x
    clc
    adc #8
    sta qy
    jsr class_at
    cmp #1
    beq @yes
    ldx ent_i
    lda e_y,x
    clc
    adc #16
    sta qy
    jsr class_at
    cmp #1
    beq @no
    cmp #2
    beq @no
@yes:
    sec
    rts
@no:
    clc
    rts

ent_step:
    stx ent_i
    lda e_type,x
    beq @walker
    jsr step_flyer
    jmp @after_move
@walker:
    jsr step_walker
@after_move:
    ldx ent_i
    lda e_alive,x
    bne @despawn_chk
    rts
@despawn_chk:
    ; Keep enemy alive when slightly offscreen left (allows backtracking); free slot >160px behind cam
    lda e_xlo,x
    clc
    adc #160
    sta tmp
    lda e_xhi,x
    adc #0
    sta tmp+1
    lda tmp
    cmp cam_lo
    lda tmp+1
    sbc cam_hi
    bcs @collide
    lda #0
    sta e_alive,x
    rts
@collide:
    lda state
    cmp #ST_PLAY
    bne @r
    lda e_xlo,x
    sec
    sbc px_lo
    sta tmp
    lda e_xhi,x
    sbc px_hi
    sta tmp+1
    lda tmp
    clc
    adc #11
    sta tmp
    lda tmp+1
    adc #0
    bne @r
    lda tmp
    cmp #23
    bcs @r
    lda e_y,x
    sec
    sbc py
    clc
    adc #13
    cmp #27
    bcs @r
    ; Forgiving stomp: falling/apex AND player bottom/center above enemy midline
    lda vy_hi
    bmi @hurt
    lda py
    clc
    adc #8
    cmp e_y,x
    bcc @stomp
    lda e_y,x
    clc
    adc #6
    cmp old_feet
    bcs @stomp
@hurt:
    lda invuln
    bne @r
    jmp kill_player
@stomp:
    lda #0
    sta e_alive,x
    lda #12
    sta invuln
    lda pad
    and #PAD_A
    beq @low_b
    lda #$C0
    sta vy_lo
    lda #$FB
    sta vy_hi
    jmp @stomp_fx
@low_b:
    lda #$00
    sta vy_lo
    lda #$FD
    sta vy_hi
@stomp_fx:
    ldx #1
    jsr add_score
    lda #SFX_STOMP
    jmp play_sfx
@r:
    rts

step_walker:
    lda #8
    jsr ent_qx
    lda e_y,x
    clc
    adc #16
    sta qy
    jsr class_at
    ldx ent_i
    cmp #1
    beq @ground
    cmp #2
    beq @ground
    lda e_y,x
    clc
    adc #2
    sta e_y,x
    cmp #224
    bcc @done
    lda #0
    sta e_alive,x
@done:
    rts
@ground:
    lda qy
    and #$F0
    sec
    sbc #16
    sta e_y,x
    lda frame
    and #1
    beq @done
    lda e_dir,x
    bne @mleft
    lda #16
    jsr ent_qx
    jsr ent_blocked
    ldx ent_i
    bcs @turn
    inc e_xlo,x
    bne @done
    inc e_xhi,x
    rts
@mleft:
    lda #$FF
    jsr ent_qx
    jsr ent_blocked
    ldx ent_i
    bcs @turn
    lda e_xlo,x
    bne @nodec
    dec e_xhi,x
@nodec:
    dec e_xlo,x
    rts
@turn:
    lda e_dir,x
    eor #1
    sta e_dir,x
    rts

step_flyer:
    lda frame
    and #1
    beq @bob
    lda e_dir,x
    bne @ml
    lda #16
    jsr ent_qx
    lda e_y,x
    clc
    adc #8
    sta qy
    jsr class_at
    ldx ent_i
    cmp #1
    beq @turn
    inc e_xlo,x
    bne @bob
    inc e_xhi,x
    jmp @bob
@ml:
    lda #$FF
    jsr ent_qx
    lda e_xhi,x
    bne @chk_w
    lda e_xlo,x
    cmp #16
    bcc @turn
@chk_w:
    lda e_y,x
    clc
    adc #8
    sta qy
    jsr class_at
    ldx ent_i
    cmp #1
    beq @turn
    lda e_xlo,x
    bne @nd
    dec e_xhi,x
@nd:
    dec e_xlo,x
    jmp @bob
@turn:
    lda e_dir,x
    eor #1
    sta e_dir,x
@bob:
    lda frame
    lsr
    lsr
    sta tmp
    txa
    asl
    asl
    clc
    adc tmp
    and #$0F
    tay
    lda e_base_y,x
    clc
    adc FLY_WAVE,y
    sta e_y,x
    rts

; ---------------------------------------------------------------- sprites
draw16:
    ldy oam_i
    lda tmp+1
    sec
    sbc #1
    sta oam,y
    sta oam+4,y
    clc
    adc #8
    sta oam+8,y
    sta oam+12,y
    ldx tmp+2
    lda tmp+3
    and #$40
    beq @nf
    inx
@nf:
    txa
    sta oam+1,y
    clc
    adc #2
    sta oam+9,y
    txa
    eor #1
    sta oam+5,y
    clc
    adc #2
    sta oam+13,y
    lda tmp+3
    sta oam+2,y
    sta oam+6,y
    sta oam+10,y
    sta oam+14,y
    lda tmp
    sta oam+3,y
    sta oam+11,y
    clc
    adc #8
    sta oam+7,y
    sta oam+15,y
    tya
    clc
    adc #16
    sta oam_i
    rts

draw_hud:
    ldy #0
    ldx #0
@d:
    lda #11
    sta oam,y
    lda score,x
    clc
    adc #$30
    sta oam+1,y
    lda #2
    sta oam+2,y
    txa
    asl
    asl
    asl
    clc
    adc #16
    sta oam+3,y
    iny
    iny
    iny
    iny
    inx
    cpx #4
    bne @d
    ; Heart + lives at y=11 (6 sprites total on scanline y=11)
    lda #11
    sta oam,y
    sta oam+4,y
    lda #SPR_HEART
    sta oam+1,y
    lda lives
    clc
    adc #$30
    sta oam+5,y
    lda #2
    sta oam+2,y
    sta oam+6,y
    lda #208
    sta oam+3,y
    lda #218
    sta oam+7,y
    ; Stage indicator "1-N" at y=21 (separate scanline: 3 sprites)
    lda #21
    sta oam+8,y
    sta oam+12,y
    sta oam+16,y
    lda #'1'
    sta oam+9,y
    lda #SPR_DASH
    sta oam+13,y
    lda level
    clc
    adc #$31
    sta oam+17,y
    lda #2
    sta oam+10,y
    sta oam+14,y
    sta oam+18,y
    lda #116
    sta oam+11,y
    lda #124
    sta oam+15,y
    lda #132
    sta oam+19,y
    tya
    clc
    adc #20
    sta oam_i
    rts

draw_sprites:
    lda state
    cmp #ST_PLAY
    beq @go
    cmp #ST_DYING
    beq @go
    cmp #ST_PAUSE
    beq @paused
    rts
@paused:
    jsr hide_sprites
    jsr draw_hud
    ldy oam_i
    ldx #0
@pb:
    lda #112
    sta oam,y
    lda STR_PAUSE,x
    sta oam+1,y
    lda #2
    sta oam+2,y
    txa
    asl
    asl
    asl
    clc
    adc #108
    sta oam+3,y
    iny
    iny
    iny
    iny
    inx
    cpx #5
    bne @pb
    sty oam_i
    rts
@go:
    jsr hide_sprites
    jsr draw_hud
    lda state
    cmp #ST_DYING
    bne @pinv
    lda frame
    and #4
    bne @bolt
    jmp @player
@pinv:
    lda invuln
    beq @player
    lda frame
    and #2
    bne @bolt
@player:
    lda px_lo
    sec
    sbc cam_lo
    sta tmp
    lda py
    sta tmp+1
    ldy #SPR_PLAYER_J
    lda on_ground
    beq @sel
    ldy #SPR_PLAYER
    lda moving
    beq @sel
    lda frame
    and #8
    beq @sel
    ldy #SPR_PLAYER_B
@sel:
    sty tmp+2
    lda #0
    ldx facing
    beq @nf
    lda #$40
@nf:
    sta tmp+3
    jsr draw16
@bolt:
    lda bolt_alive
    beq @ents
    lda bolt_xlo
    sec
    sbc cam_lo
    sta tmp
    lda bolt_xhi
    sbc cam_hi
    bne @ents
    lda tmp
    cmp #248
    bcs @ents
    ldy oam_i
    lda bolt_y
    sec
    sbc #1
    sta oam,y
    lda #SPR_BOLT
    sta oam+1,y
    lda #2
    sta oam+2,y
    lda tmp
    sta oam+3,y
    tya
    clc
    adc #4
    sta oam_i
@ents:
    inc ent_rot
    lda ent_rot
    cmp #MAX_ENT
    bcc @rot
    lda #0
    sta ent_rot
@rot:
    ldx ent_rot
    lda #MAX_ENT
    sta ent_cnt
@el:
    stx ent_i
    lda e_alive,x
    beq @en
    lda e_xlo,x
    sec
    sbc cam_lo
    sta tmp
    lda e_xhi,x
    sbc cam_hi
    bne @en
    lda tmp
    cmp #241
    bcs @en
    lda e_y,x
    sta tmp+1
    lda e_type,x
    beq @ewalk
    ldy #SPR_FLYER
    lda frame
    and #8
    beq @efly_ok
    ldy #SPR_FLYER_B
@efly_ok:
    sty tmp+2
    lda e_dir,x
    bne @efly_l
    lda #$43
    jmp @eattr
@efly_l:
    lda #$03
    jmp @eattr
@ewalk:
    ldy #SPR_ENEMY
    lda frame
    and #16
    beq @ef
    ldy #SPR_ENEMY_B
@ef:
    sty tmp+2
    lda e_dir,x
    bne @ewalk_l
    lda #$41
    jmp @eattr
@ewalk_l:
    lda #$01
@eattr:
    sta tmp+3
    jsr draw16
@en:
    ldx ent_i
    inx
    cpx #MAX_ENT
    bne @nw
    ldx #0
@nw:
    dec ent_cnt
    bne @el
    rts

; ---------------------------------------------------------------- data
.segment "RODATA"
STR_PRESS: .byte "PRESS START", 0
STR_CLEAR: .byte "LEVEL CLEAR!", 0
STR_WIN:   .byte "YOU WIN!", 0
STR_OVER:  .byte "GAME OVER", 0
STR_SCORE: .byte "SCORE "
STR_PAUSE: .byte "PAUSE"

; channel base, then 4 register values
SFX_TABLE:
    .byte $00, $98, $9A, $C0, $81   ; jump: pulse1 sweep up
    .byte $04, $98, $89, $60, $10   ; collect: pulse2 fast rise
    .byte $0C, $1F, $00, $05, $10   ; stomp: noise burst
    .byte $00, $9F, $B2, $40, $B0   ; die: pulse1 sweep down
    .byte $04, $98, $AB, $00, $42   ; win: pulse2 long rise
    .byte $04, $96, $8B, $50, $10   ; shot: pulse2 sparkle cast

; 16-entry sine bob offset for flyers (-10..+10 px)
FLY_WAVE:
    .byte 0, 4, 7, 9, 10, 9, 7, 4, 0, $FC, $F9, $F7, $F6, $F7, $F9, $FC

; NTSC APU note table (0=rest, 1..27: C3, D3, Eb3, E3..G5)
NOTE_LO:
    .byte $00, $56, $F9, $CE, $A6, $80, $3A, $1A, $FB, $DF, $C4, $AB, $7C, $67
    .byte $52, $3F, $2D, $1C, $0C, $FD, $EF, $E1, $D5, $BD, $B3, $A9, $9F, $8E
NOTE_HI:
    .byte $00, $03, $02, $02, $02, $02, $02, $02, $01, $01, $01, $01, $01, $01
    .byte $01, $01, $01, $01, $01, $00, $00, $00, $00, $00, $00, $00, $00, $00

; 32-step 4-channel nocturnal adventure loop (C minor, ~140 BPM @ 8 frames/step)
BGM_LEAD:
    .byte 17,  0, 19, 20, 22,  0, 20, 19, 17,  0,  0, 17, 19,  0, 20,  0
    .byte 22,  0, 23, 22, 20,  0, 19, 17, 15,  0, 17,  0, 19,  0,  0,  0
BGM_HARM:
    .byte 11, 13, 17, 13, 15, 18, 22, 18, 17, 20, 23, 20, 17, 21, 23, 21
    .byte 11, 13, 17, 13, 15, 18, 22, 18, 12, 15, 20, 15, 17, 21, 23,  0
BGM_BASS:
    .byte  1,  0,  1,  0,  5,  0,  5,  0,  3,  0,  3,  0,  6,  0,  6,  0
    .byte  1,  0,  1,  0,  5,  0,  5,  0,  2,  0,  2,  0,  6,  0,  5,  0
; 0=rest, 1=kick, 2=snare, 3=hi-hat
BGM_DRUM:
    .byte  1,  3,  3,  3,  2,  3,  1,  3,  1,  3,  3,  3,  2,  3,  3,  2
    .byte  1,  3,  3,  3,  2,  3,  1,  3,  1,  3,  2,  3,  1,  2,  3,  3

JINGLE_WIN:
    .byte 11, 13, 17, 22, 23, 27, $FF
JINGLE_DIE:
    .byte 17, 15, 13, 11, $FF

.ifdef MAPPER_30
BANK_TABLE:
    .byte 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15
    .byte 16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31
.endif

.include "data.inc"

.segment "VECTORS"
    .addr nmi, reset, irq

.ifdef MAPPER_30
.segment "CHRDATA"
CHR_DATA:
    .incbin "chr.bin"
.else
.segment "CHARS"
    .incbin "chr.bin"
.endif
