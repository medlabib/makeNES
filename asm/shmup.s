; NES Forge - horizontal shoot-'em-up engine (NROM or UNROM 512 / mapper 30, ca65)
; Continuous scrolling space backdrop, 8-way bounded ship movement, player & enemy
; projectiles, enemy waves, score/lives sprite HUD, APU SFX.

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
PAD_U     = $08
PAD_D     = $04
PAD_L     = $02
PAD_R     = $01

ST_TITLE = 0
ST_PLAY  = 1
ST_DYING = 2
ST_MSG   = 3
ST_PAUSE = 4

MAX_ENT   = 4
MAX_PB    = 4
MAX_EB    = 4

SPR_PLAYER   = $80
SPR_PLAYER_B = $84
SPR_ENEMY    = $88
SPR_ENEMY_B  = $8C
SPR_HEART    = $90
SPR_BP       = $91
SPR_BE       = $92

SFX_SHOT    = 0
SFX_HIT     = 1
SFX_DIE     = 2
SFX_WIN     = 3

.segment "ZEROPAGE"
frame_done:  .res 1
frame:       .res 1
lag_count:   .res 1
state:       .res 1
pad:         .res 1
pad_prev:    .res 1
pad_new:     .res 1
ctrl_sh:     .res 1
mask_sh:     .res 1
nmi_tmp:     .res 1
tmp:         .res 4
ptr:         .res 2
ent_ptr:     .res 2
msg_ptr:     .res 2
cam_lo:      .res 1
cam_hi:      .res 1
maxcam_lo:   .res 1
maxcam_hi:   .res 1
level_cols:  .res 1
next_col:    .res 1
spawn_idx:   .res 1
px_sub:      .res 1
px_lo:       .res 1
px_hi:       .res 1
py_sub:      .res 1
py:          .res 1
fire_cd:     .res 1
shots_fired: .res 1
invuln:      .res 1
lives:       .res 1
level:       .res 1
timer:       .res 1
next_state:  .res 1
oam_i:       .res 1
ent_i:       .res 1
ent_rot:     .res 1
ent_cnt:     .res 1
sfx_t:       .res 1
sfx_p1_t:    .res 1
sfx_p2_t:    .res 1
sfx_noise_t: .res 1
mus_idx:     .res 1
mus_t:       .res 1
jingle_mode: .res 1
jingle_idx:  .res 1
score:       .res 4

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
e_alive:  .res MAX_ENT
e_x:      .res MAX_ENT
e_y:      .res MAX_ENT
e_cd:     .res MAX_ENT
pb_alive: .res MAX_PB
pb_x:     .res MAX_PB
pb_y:     .res MAX_PB
eb_alive: .res MAX_EB
eb_x:     .res MAX_EB
eb_y:     .res MAX_EB
str_buf:  .res 12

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
    jsr load_palette
    lda #$88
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
    jsr draw_sprites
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

flush_vram:
    lda col_flag
    beq @done
    lda ctrl_sh
    ldx mask_sh
    bne @n1
    and #$7F
@n1:
    ora #$04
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
    bne @n2
    and #$7F
@n2:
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
@done:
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
    sta PPUCTRL
    rts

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
    jsr set_scroll
    lda #$1E
    sta mask_sh
    sta PPUMASK
    rts

hide_sprites:
    lda #$FF
    ldx #0
@l:
    sta oam,x
    inx
    bne @l
    rts

load_palette:
    lda PPUSTATUS
    lda #$3F
    sta PPUADDR
    lda #0
    sta PPUADDR
    ldx #0
@l:
    lda PALETTES,x
    sta PPUDATA
    inx
    cpx #32
    bne @l
    rts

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
    cmp #SFX_SHOT
    beq @p1
    cmp #SFX_DIE
    beq @p1
    cmp #SFX_WIN
    beq @p2
    cmp #SFX_HIT
    beq @ns
    jmp @write
@p1:
    lda #9
    sta sfx_p1_t
    jmp @write
@p2:
    lda #12
    sta sfx_p2_t
    jmp @write
@ns:
    lda #8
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
    lda #7
    sta mus_t
    ldx mus_idx
    lda sfx_p1_t
    bne @harm
    lda BGM_LEAD,x
    beq @m_rest
    tay
    lda #$96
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
    lda sfx_noise_t
    bne @adv
    lda BGM_DRUM,x
    beq @adv
    cmp #1
    beq @kick
    cmp #2
    beq @snare
    lda #$12
    sta $400C
    lda #$01
    sta $400E
    lda #$10
    sta $400F
    jmp @adv
@kick:
    lda #$18
    sta $400C
    lda #$0E
    sta $400E
    lda #$18
    sta $400F
    jmp @adv
@snare:
    lda #$1A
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
    lda #6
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

; Input: tmp = metatile col, tmp+1 = metatile row -> fills str_buf+0..3 (TL,TR,BL,BR)
compute_space_tiles:
    lda #0
    sta str_buf
    sta str_buf+1
    sta str_buf+2
    sta str_buf+3
    ; Top & bottom orbital station girder framing (rows 0 and 14)
    lda tmp+1
    bne @not_top
    lda tmp
    and #3
    beq @top_d
    lda #$EC
    sta str_buf
    sta str_buf+1
    rts
@top_d:
    lda #$EC
    sta str_buf
    lda #$ED
    sta str_buf+1
    rts
@not_top:
    cmp #14
    bne @planet_chk
    lda #$ED
    sta str_buf+2
    sta str_buf+3
    rts
@planet_chk:
    ; Distant ringed gas giant every 16 cols (local col 10..11, row 3 only)
    lda tmp+1
    cmp #3
    bne @neb_chk
    lda tmp
    and #$0F
    cmp #10
    beq @pl_l
    cmp #11
    beq @pl_r
    jmp @neb_chk
@pl_l:
    lda #$E6
    sta str_buf+1
    lda #$EA
    sta str_buf+2
    lda #$E8
    sta str_buf+3
    rts
@pl_r:
    lda #$E7
    sta str_buf
    lda #$E9
    sta str_buf+2
    lda #$EB
    sta str_buf+3
    rts
@neb_chk:
    ; Continuous horizontal cosmic nebula ribbons (row 6 cols 2..4, row 11 cols 12..14)
    lda tmp+1
    cmp #6
    beq @neb_a
    cmp #11
    beq @neb_b
    jmp @stars
@neb_a:
    lda tmp
    and #$0F
    sec
    sbc #2
    jmp @neb_idx
@neb_b:
    lda tmp
    and #$0F
    sec
    sbc #12
@neb_idx:
    cmp #0
    beq @n_l
    cmp #1
    beq @n_m
    cmp #2
    beq @n_r
    jmp @stars
@n_l:
    lda #$E2
    sta str_buf
    lda #$E3
    sta str_buf+1
    rts
@n_m:
    lda #$E3
    sta str_buf
    sta str_buf+1
    lda #$E5
    sta str_buf+2
    rts
@n_r:
    lda #$E3
    sta str_buf
    lda #$E4
    sta str_buf+1
    rts
@stars:
    ; Sparse multi-depth stars & dust streaks (bit-mixed hash avoids diagonal stripes)
    lda tmp
    asl
    asl
    clc
    adc tmp
    sta tmp+2
    lda tmp+1
    asl
    clc
    adc tmp+1
    eor tmp+2
    and #$0F
    cmp #1
    beq @s1
    cmp #5
    beq @s2
    cmp #9
    beq @s3
    cmp #13
    beq @s4
    rts
@s1:
    lda #$E0
    sta str_buf+1
    rts
@s2:
    lda #$E1
    sta str_buf+2
    rts
@s3:
    lda #$EF
    sta str_buf
    lda #$E0
    sta str_buf+3
    rts
@s4:
    lda #$EE
    sta str_buf
    rts

goto_title:
    jsr ppu_off
    lda #$FF
    jsr clear_nt
    jsr silence_apu
    lda #0
    sta jingle_mode
    ; Render starfield, cosmic nebula, ringed planet, and girders behind title
    lda #0
    sta tmp+1
@bg_r:
    lda #0
    sta tmp
@bg_c:
    jsr compute_space_tiles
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
    cmp #15
    bne @bg_r
    lda #<TITLE_STR
    sta ptr
    lda #>TITLE_STR
    sta ptr+1
    lda #10
    jsr print_center
    lda #<STR_PRESS
    sta ptr
    lda #>STR_PRESS
    sta ptr+1
    lda #18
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
    lda #110
    sta tmp+1
    lda frame
    and #8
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
    sta shots_fired
    jmp start_level
@msg:
    lda next_state
    beq @title
    jmp start_level
@title:
    jmp goto_title

start_level:
    jsr ppu_off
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
    ora maxcam_lo
    bne @has_cam
    lda #1
    sta maxcam_hi
@has_cam:
    lda LVL_ENT_LO,x
    sta ent_ptr
    lda LVL_ENT_HI,x
    sta ent_ptr+1
    lda #32
    sta px_lo
    lda #112
    sta py
    lda #0
    sta px_hi
    sta px_sub
    sta py_sub
    sta cam_lo
    sta cam_hi
    sta spawn_idx
    sta fire_cd
    sta invuln
    sta col_flag
    sta next_col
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
    ldx #MAX_PB-1
@cp:
    sta pb_alive,x
    sta eb_alive,x
    dex
    bpl @cp
    lda #17
    sta timer
@draw:
    jsr build_column
    jsr flush_vram
    dec timer
    bne @draw
    lda #ST_PLAY
    sta state
    jsr draw_sprites
    jmp ppu_on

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

build_column:
    lda next_col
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
    lda next_col
    and #$0F
    asl
    sta col_lo
    lda next_col
    and #$0F
    lsr
    ora #$C0
    sta attr_lo
    lda next_col
    and #$FE
    ldx #0
    jsr fetch_col
    lda next_col
    ora #$01
    ldx #16
    jsr fetch_col
    lda next_col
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
    beq @sp_mt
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
@sp_mt:
    lda next_col
    sta tmp
    sty tmp+1
    jsr compute_space_tiles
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
    jsr spawn_check
    inc next_col
    rts

spawn_check:
@loop:
    lda spawn_idx
    asl
    tay
    lda (ent_ptr),y
    cmp #$FF
    beq @r
    cmp next_col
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
    lda #240
    sta e_x,x
    iny
    lda (ent_ptr),y
    asl
    asl
    asl
    asl
    sta e_y,x
    lda #1
    sta e_alive,x
    lda #40
    sta e_cd,x
@skip:
    inc spawn_idx
    jmp @loop

play_frame:
    lda invuln
    beq @mv
    dec invuln
@mv:
    ; Normalize 8-way movement: cardinal = 2.00 px ($0200), diagonal = ~1.41 px ($016A)
    lda #0
    sta tmp
    lda #2
    sta tmp+1
    lda pad
    and #(PAD_L | PAD_R)
    beq @spd_ok
    lda pad
    and #(PAD_U | PAD_D)
    beq @spd_ok
    lda #$6A
    sta tmp
    lda #1
    sta tmp+1
@spd_ok:
    lda pad
    and #PAD_R
    beq @l
    lda px_sub
    clc
    adc tmp
    sta px_sub
    lda px_lo
    adc tmp+1
    cmp #221
    bcs @l
    sta px_lo
@l:
    lda pad
    and #PAD_L
    beq @u
    lda px_sub
    sec
    sbc tmp
    sta px_sub
    lda px_lo
    sbc tmp+1
    bcc @u
    cmp #16
    bcc @u
    sta px_lo
@u:
    lda pad
    and #PAD_U
    beq @d
    lda py_sub
    sec
    sbc tmp
    sta py_sub
    lda py
    sbc tmp+1
    bcc @d
    cmp #24
    bcc @d
    sta py
@d:
    lda pad
    and #PAD_D
    beq @fire
    lda py_sub
    clc
    adc tmp
    sta py_sub
    lda py
    adc tmp+1
    cmp #205
    bcs @fire
    sta py
@fire:
    lda fire_cd
    beq @can_fire
    dec fire_cd
    jmp @scroll
@can_fire:
    lda pad
    and #(PAD_A | PAD_B)
    beq @scroll
    jsr spawn_player_bullet
@scroll:
    inc cam_lo
    bne @chk_end
    inc cam_hi
@chk_end:
    lda cam_lo
    cmp maxcam_lo
    lda cam_hi
    sbc maxcam_hi
    bcc @stream
    jmp reach_exit
@stream:
    lda col_flag
    bne @upd
    jsr cam_col
    clc
    adc #17
    cmp next_col
    bcc @upd
    jsr build_column
@upd:
    jsr update_bullets
    jsr update_enemies
    jmp draw_sprites

spawn_player_bullet:
    ldx #0
@f:
    lda pb_alive,x
    beq @got
    inx
    cpx #MAX_PB
    bne @f
    rts
@got:
    lda #1
    sta pb_alive,x
    lda px_lo
    clc
    adc #14
    sta pb_x,x
    lda py
    clc
    adc #4
    sta pb_y,x
    lda #10
    sta fire_cd
    inc shots_fired
    lda #SFX_SHOT
    jmp play_sfx

update_bullets:
    ldx #0
@p:
    lda pb_alive,x
    beq @pn
    lda pb_x,x
    clc
    adc #4
    cmp #248
    bcc @pok
    lda #0
    sta pb_alive,x
    beq @pn
@pok:
    sta pb_x,x
@pn:
    inx
    cpx #MAX_PB
    bne @p
    ldx #0
@e:
    lda eb_alive,x
    beq @en
    lda eb_x,x
    sec
    sbc #2
    cmp #250
    bcs @ekill
    sta eb_x,x
    ; Hit player?
    lda invuln
    bne @en
    lda eb_x,x
    sec
    sbc px_lo
    clc
    adc #6
    cmp #21
    bcs @en
    lda eb_y,x
    sec
    sbc py
    clc
    adc #6
    cmp #21
    bcs @en
    lda #0
    sta eb_alive,x
    jmp hurt_player
@ekill:
    lda #0
    sta eb_alive,x
@en:
    inx
    cpx #MAX_EB
    bne @e
    rts

update_enemies:
    ldx #0
@l:
    lda e_alive,x
    bne @alive
    jmp @next
@alive:
    dec e_x,x
    bne @bob
    lda #0
    sta e_alive,x
    jmp @next
@bob:
    lda frame
    and #16
    beq @up
    lda e_y,x
    cmp #200
    bcs @shoot
    inc e_y,x
    jmp @shoot
@up:
    lda e_y,x
    cmp #28
    bcc @shoot
    dec e_y,x
@shoot:
    dec e_cd,x
    bne @pcol
    lda #90
    sta e_cd,x
    txa
    pha
    jsr spawn_enemy_bullet
    pla
    tax
@pcol:
    ; Check player bullets vs enemy x
    ldy #0
@b:
    lda pb_alive,y
    beq @bn
    lda pb_x,y
    sec
    sbc e_x,x
    clc
    adc #7
    cmp #23
    bcs @bn
    lda pb_y,y
    sec
    sbc e_y,x
    clc
    adc #7
    cmp #23
    bcs @bn
    lda #0
    sta pb_alive,y
    sta e_alive,x
    txa
    pha
    ldx #2
    jsr add_score
    lda #SFX_HIT
    jsr play_sfx
    pla
    tax
    jmp @next
@bn:
    iny
    cpy #MAX_PB
    bne @b
    ; Enemy body vs player
    lda invuln
    bne @next
    lda e_x,x
    sec
    sbc px_lo
    clc
    adc #10
    cmp #21
    bcs @next
    lda e_y,x
    sec
    sbc py
    clc
    adc #10
    cmp #21
    bcs @next
    jmp hurt_player
@next:
    inx
    cpx #MAX_ENT
    bcs @done
    jmp @l
@done:
    rts

spawn_enemy_bullet:
    sta tmp
    lda e_x,x
    sta tmp+1
    lda e_y,x
    sta tmp+2
    ldy #0
@f:
    lda eb_alive,y
    beq @got
    iny
    cpy #MAX_EB
    bne @f
    rts
@got:
    lda #1
    sta eb_alive,y
    lda tmp+1
    sta eb_x,y
    lda tmp+2
    clc
    adc #4
    sta eb_y,y
    rts

hurt_player:
    dec lives
    beq @die
    lda #60
    sta invuln
    lda #SFX_DIE
    jmp play_sfx
@die:
    lda #ST_DYING
    sta state
    lda #60
    sta timer
    lda #2
    jmp start_jingle

dying_frame:
    dec timer
    bne @d
    lda #<STR_OVER
    sta msg_ptr
    lda #>STR_OVER
    sta msg_ptr+1
    lda #0
    sta next_state
    jmp show_message
@d:
    jmp draw_sprites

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
    tya
    clc
    adc #8
    sta oam_i
    rts

draw_sprites:
    jsr hide_sprites
    jsr draw_hud
    lda state
    cmp #ST_PAUSE
    bne @play_spr
    ldy oam_i
    ldx #0
@pbn_s:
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
    bne @pbn_s
    sty oam_i
    rts
@play_spr:
    lda invuln
    and #4
    bne @pb
    lda px_lo
    sta tmp
    lda py
    sta tmp+1
    ldy #SPR_PLAYER
    lda frame
    and #4
    beq @ps
    ldy #SPR_PLAYER_B
@ps:
    sty tmp+2
    lda #0
    sta tmp+3
    jsr draw16
@pb:
    ldx #0
@pbl:
    lda pb_alive,x
    beq @pbn
    ldy oam_i
    lda pb_y,x
    sec
    sbc #1
    sta oam,y
    lda #SPR_BP
    sta oam+1,y
    lda #2
    sta oam+2,y
    lda pb_x,x
    sta oam+3,y
    tya
    clc
    adc #4
    sta oam_i
@pbn:
    inx
    cpx #MAX_PB
    bne @pbl
    ldx #0
@ebl:
    lda eb_alive,x
    beq @ebn
    ldy oam_i
    lda eb_y,x
    sec
    sbc #1
    sta oam,y
    lda #SPR_BE
    sta oam+1,y
    lda #1
    sta oam+2,y
    lda eb_x,x
    sta oam+3,y
    tya
    clc
    adc #4
    sta oam_i
@ebn:
    inx
    cpx #MAX_EB
    bne @ebl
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
    lda e_x,x
    sta tmp
    lda e_y,x
    sta tmp+1
    ldy #SPR_ENEMY
    lda frame
    and #8
    beq @ef
    ldy #SPR_ENEMY_B
@ef:
    sty tmp+2
    lda #1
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

.segment "RODATA"
STR_PRESS: .byte "PRESS START", 0
STR_CLEAR: .byte "STAGE CLEAR!", 0
STR_WIN:   .byte "YOU WIN!", 0
STR_OVER:  .byte "GAME OVER", 0
STR_SCORE: .byte "SCORE "
STR_PAUSE: .byte "PAUSE"

SFX_TABLE:
    .byte $00, $98, $93, $30, $10
    .byte $0C, $1F, $00, $06, $18
    .byte $00, $9F, $B2, $40, $B0
    .byte $04, $98, $AB, $00, $42

; NTSC APU note table (0=rest, 1..27: C3, D3, Eb3, E3..G5)
NOTE_LO:
    .byte $00, $56, $F9, $CE, $A6, $80, $3A, $1A, $FB, $DF, $C4, $AB, $7C, $67
    .byte $52, $3F, $2D, $1C, $0C, $FD, $EF, $E1, $D5, $BD, $B3, $A9, $9F, $8E
NOTE_HI:
    .byte $00, $03, $02, $02, $02, $02, $02, $02, $01, $01, $01, $01, $01, $01
    .byte $01, $01, $01, $01, $01, $00, $00, $00, $00, $00, $00, $00, $00, $00

; 32-step high-energy E-minor arcade shmup loop (~160 BPM @ 7 frames/step)
BGM_LEAD:
    .byte 14,  0, 17, 21, 25,  0, 23, 21, 22,  0, 21, 19, 17,  0, 16,  0
    .byte 14,  0, 17, 21, 23,  0, 22, 21, 19,  0, 17, 16, 14,  0,  0,  0
BGM_HARM:
    .byte 14, 21, 17, 21, 14, 21, 17, 21, 11, 17, 14, 17, 12, 19, 16, 19
    .byte 14, 21, 17, 21, 14, 21, 17, 21,  8, 14, 11, 14, 10, 16, 12, 16
BGM_BASS:
    .byte  4,  0,  4,  0,  4,  0,  4,  0,  1,  0,  1,  0,  2,  0,  2,  0
    .byte  4,  0,  4,  0,  4,  0,  4,  0,  8,  0,  8,  0, 10,  0, 10,  0
BGM_DRUM:
    .byte  1,  3,  2,  3,  1,  3,  2,  3,  1,  3,  2,  3,  1,  2,  3,  2
    .byte  1,  3,  2,  3,  1,  3,  2,  3,  1,  3,  2,  3,  1,  2,  2,  3

JINGLE_WIN:
    .byte 14, 17, 21, 25, 27, $FF
JINGLE_DIE:
    .byte 21, 19, 17, 14, $FF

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
