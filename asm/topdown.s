; NES Forge - top-down adventure engine (NROM or UNROM 512 / mapper 30, ca65)
; Discrete multi-room dungeon/overworld: 4-way movement, walls, keys, locked doors,
; NPC interaction, collectibles, patrolling enemies, exit, sprite HUD, APU SFX.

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

MAX_ENT   = 6

SPR_PLAYER   = $80
SPR_PLAYER_B = $84
SPR_ENEMY    = $88
SPR_ENEMY_B  = $8C
SPR_HEART    = $90
SPR_KEY      = $93

SFX_TALK    = 0
SFX_COLLECT = 1
SFX_ATTACK  = 2
SFX_DIE     = 3
SFX_WIN     = 4

.segment "ZEROPAGE"
frame_done:   .res 1
frame:        .res 1
lag_count:    .res 1
state:        .res 1
pad:          .res 1
pad_prev:     .res 1
pad_new:      .res 1
ctrl_sh:      .res 1
mask_sh:      .res 1
nmi_tmp:      .res 1
tmp:          .res 4
ptr:          .res 2
ent_ptr:      .res 2
msg_ptr:      .res 2
cam_lo:       .res 1
cam_hi:       .res 1
level_cols:   .res 1
num_rooms:    .res 1
room:         .res 1
next_col:     .res 1
px_sub:       .res 1
px_lo:        .res 1
px_hi:        .res 1
py_sub:       .res 1
py:           .res 1
facing:       .res 1
moving:       .res 1
spd_sub:      .res 1
invuln:       .res 1
lives:        .res 1
level:        .res 1
keys:         .res 1
interact_cnt: .res 1
timer:        .res 1
next_state:   .res 1
qx_lo:        .res 1
qy:           .res 1
q_col:        .res 1
q_row:        .res 1
oam_i:        .res 1
ent_i:        .res 1
ent_rot:      .res 1
ent_cnt:      .res 1
sfx_t:        .res 1
sfx_p1_t:     .res 1
sfx_p2_t:     .res 1
sfx_noise_t:  .res 1
mus_idx:      .res 1
mus_t:        .res 1
jingle_mode:  .res 1
jingle_idx:   .res 1
score:        .res 4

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
e_y:      .res MAX_ENT
e_dir:    .res MAX_ENT
e_room:   .res MAX_ENT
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
    beq @patches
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
    lda #0
    sta PPUSCROLL
    sta PPUSCROLL
    lda ctrl_sh
    ldx mask_sh
    bne @s1
    and #$7F
@s1:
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
    cmp #SFX_TALK
    beq @p2
    cmp #SFX_COLLECT
    beq @p2
    cmp #SFX_WIN
    beq @p2
    cmp #SFX_DIE
    beq @p1
    cmp #SFX_ATTACK
    beq @ns
    jmp @write
@p1:
    lda #12
    sta sfx_p1_t
    jmp @write
@p2:
    lda #10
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
    lda #10
    sta mus_t
    ldx mus_idx
    lda sfx_p1_t
    bne @harm
    lda BGM_LEAD,x
    beq @m_rest
    tay
    lda #$94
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
    lda #$17
    sta $400C
    lda #$0E
    sta $400E
    lda #$16
    sta $400F
    jmp @adv
@snare:
    lda #$19
    sta $400C
    lda #$07
    sta $400E
    lda #$18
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
    lda #8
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

; Input: tmp = metatile col, tmp+1 = metatile row -> fills str_buf+0..3 (2x2 flagstone floor)
compute_floor_tiles:
    lda tmp
    asl
    adc tmp+1
    and #7
    cmp #2
    beq @crack
    cmp #5
    beq @pebble
    lda #$E0
    jmp @fill
@crack:
    lda #$E4
    jmp @fill
@pebble:
    lda #$E8
@fill:
    sta str_buf
    clc
    adc #1
    sta str_buf+1
    adc #1
    sta str_buf+2
    adc #1
    sta str_buf+3
    rts

goto_title:
    jsr ppu_off
    lda #$FF
    jsr clear_nt
    jsr silence_apu
    lda #0
    sta jingle_mode
    ; Draw carved dungeon stone backdrop across full title screen
    lda #0
    sta tmp+1
@bg_r:
    lda #0
    sta tmp
@bg_c:
    jsr compute_floor_tiles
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
    ; Place decorative torch sconces + stone arch pillars around title
    ldx #0
@torches:
    lda TITLE_DECOR_HI,x
    beq @td_done
    sta PPUADDR
    lda TITLE_DECOR_LO,x
    sta PPUADDR
    lda TITLE_DECOR_T,x
    sta PPUDATA
    inx
    bne @torches
@td_done:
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
    lda #112
    sta tmp+1
    lda frame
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
    sta keys
    sta interact_cnt
    jmp start_level
@msg:
    lda next_state
    beq @title
    jmp start_level
@title:
    jmp goto_title

start_level:
    jsr ppu_off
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
    lsr
    lsr
    lsr
    lsr
    sta num_rooms
    lda LVL_ENT_LO,x
    sta ent_ptr
    lda LVL_ENT_HI,x
    sta ent_ptr+1
    lda LVL_START_COL,x
    pha
    lsr
    lsr
    lsr
    lsr
    sta room
    pla
    and #$0F
    asl
    asl
    asl
    asl
    sta px_lo
    lda LVL_START_ROW,x
    asl
    asl
    asl
    asl
    sta py
    lda #0
    sta px_hi
    sta px_sub
    sta py_sub
    sta cam_lo
    sta cam_hi
    sta facing
    sta moving
    sta invuln
    sta patch_n
    sta col_flag
    sta mus_idx
    sta jingle_mode
    sta sfx_p1_t
    sta sfx_p2_t
    sta sfx_noise_t
    lda #1
    sta mus_t
    jsr load_entities
    jsr draw_room
    lda #ST_PLAY
    sta state
    jsr draw_sprites
    jmp ppu_on

load_entities:
    lda #0
    ldx #MAX_ENT-1
@clr:
    sta e_alive,x
    dex
    bpl @clr
    ldx #0
    ldy #0
@loop:
    lda (ent_ptr),y
    cmp #$FF
    beq @done
    sta tmp
    lsr
    lsr
    lsr
    lsr
    sta e_room,x
    lda tmp
    and #$0F
    asl
    asl
    asl
    asl
    sta e_xlo,x
    iny
    lda (ent_ptr),y
    asl
    asl
    asl
    asl
    sta e_y,x
    iny
    lda #1
    sta e_alive,x
    sta e_dir,x
    inx
    cpx #MAX_ENT
    bne @loop
@done:
    rts

; Draw the 16-col slice for `room` onto nametable 0 ($2000).
draw_room:
    lda #0
    jsr clear_nt
    lda #0
    sta next_col
@loop:
    jsr build_room_col
    jsr flush_vram
    inc next_col
    lda next_col
    cmp #16
    bne @loop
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

; global col from room + qx_lo
class_at:
    lda qy
    cmp #240
    bcs @solid
    lsr
    lsr
    lsr
    lsr
    sta q_row
    lda room
    asl
    asl
    asl
    asl
    sta tmp
    lda qx_lo
    lsr
    lsr
    lsr
    lsr
    ora tmp
    sta q_col
    cmp level_cols
    bcs @solid
    jsr get_mt
    tax
    lda MT_COL,x
    rts
@solid:
    lda #1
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

build_room_col:
    lda #$20
    sta col_hi
    lda #$23
    sta attr_hi
    lda next_col
    asl
    sta col_lo
    lda next_col
    lsr
    ora #$C0
    sta attr_lo
    lda room
    asl
    asl
    asl
    asl
    sta tmp+2
    lda next_col
    and #$FE
    ora tmp+2
    ldx #0
    jsr fetch_col
    lda next_col
    ora #$01
    ora tmp+2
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
    beq @fl_mt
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
@fl_mt:
    lda next_col
    sta tmp
    sty tmp+1
    jsr compute_floor_tiles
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

; queue blanking of metatile at q_col (global) / q_row on nametable 0
queue_clear_tile:
    jsr clear_mt
    lda patch_n
    cmp #5
    bcs @done
    lda q_col
    and #$0F
    sta tmp
    lda q_row
    sta tmp+1
    jsr compute_floor_tiles
    lda q_row
    lsr
    lsr
    ora #$20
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
@done:
    rts

; A = collision class -> carry set if blocking movement
is_solid:
    cmp #1
    beq @yes
    cmp #6
    beq @yes
    cmp #8
    beq @yes
    clc
    rts
@yes:
    sec
    rts

blocked_at:
    lda px_lo
    clc
    adc #3
    sta qx_lo
    lda py
    clc
    adc #3
    sta qy
    jsr class_at
    jsr is_solid
    bcs @yes
    lda px_lo
    clc
    adc #12
    sta qx_lo
    jsr class_at
    jsr is_solid
    bcs @yes
    lda py
    clc
    adc #13
    sta qy
    jsr class_at
    jsr is_solid
    bcs @yes
    lda px_lo
    clc
    adc #3
    sta qx_lo
    jsr class_at
    jmp is_solid
@yes:
    sec
    rts

play_frame:
    lda invuln
    beq @ninv
    dec invuln
@ninv:
    lda #0
    sta moving
    ; Normalize 4/8-way movement: cardinal = 1.50 px ($0180), diagonal = 1.00 px/axis ($0100 -> 1.41 px)
    lda #$80
    sta spd_sub
    lda pad
    and #(PAD_L | PAD_R)
    beq @spd_ok
    lda pad
    and #(PAD_U | PAD_D)
    beq @spd_ok
    lda #0
    sta spd_sub
@spd_ok:
    ; Save old coords for revert on solid hit.
    lda px_lo
    sta tmp+2
    lda py
    sta tmp+3
    ; Right / Left
    lda pad
    and #PAD_R
    beq @left
    lda #0
    sta facing
    lda #1
    sta moving
    lda px_sub
    clc
    adc spd_sub
    sta px_sub
    lda px_lo
    adc #1
    sta px_lo
    cmp #240
    bcc @chk_x
    lda room
    clc
    adc #1
    cmp num_rooms
    bcs @clamp_r
    sta room
    lda #16
    sta px_lo
    jsr blocked_at
    bcc @ok_r
    dec room
    lda tmp+2
    sta px_lo
    jmp @done_x
@ok_r:
    jsr ppu_off
    jsr draw_room
    jsr ppu_on
    jmp @done_x
@clamp_r:
    lda #239
    sta px_lo
    jmp @chk_x
@left:
    lda pad
    and #PAD_L
    beq @done_x
    lda #1
    sta facing
    sta moving
    lda px_sub
    sec
    sbc spd_sub
    sta px_sub
    lda px_lo
    sbc #1
    sta px_lo
    bcs @chk_x
    lda room
    beq @clamp_l
    dec room
    lda #224
    sta px_lo
    jsr blocked_at
    bcc @ok_l
    inc room
    lda tmp+2
    sta px_lo
    jmp @done_x
@ok_l:
    jsr ppu_off
    jsr draw_room
    jsr ppu_on
    jmp @done_x
@clamp_l:
    lda #0
    sta px_lo
@chk_x:
    jsr blocked_at
    bcc @done_x
    lda tmp+2
    sta px_lo
@done_x:
    ; Up / Down
    lda py
    sta tmp+3
    lda pad
    and #PAD_D
    beq @up
    lda #1
    sta moving
    lda py_sub
    clc
    adc spd_sub
    sta py_sub
    lda py
    adc #1
    sta py
    cmp #224
    bcc @chk_y
    lda #223
    sta py
    jmp @chk_y
@up:
    lda pad
    and #PAD_U
    beq @done_y
    lda #1
    sta moving
    lda py_sub
    sec
    sbc spd_sub
    sta py_sub
    lda py
    sbc #1
    sta py
    cmp #16
    bcs @chk_y
    lda #16
    sta py
@chk_y:
    jsr blocked_at
    bcc @done_y
    lda tmp+3
    sta py
@done_y:
    ; Check tile pickups / exit at player center.
    lda px_lo
    clc
    adc #8
    sta qx_lo
    lda py
    clc
    adc #8
    sta qy
    jsr class_at
    cmp #4
    bne @n4
    jsr queue_clear_tile
    ldx #2
    jsr add_score
    lda #SFX_COLLECT
    jsr play_sfx
    jmp @interact
@n4:
    cmp #7
    bne @n7
    jsr queue_clear_tile
    inc keys
    lda #SFX_COLLECT
    jsr play_sfx
    jmp @interact
@n7:
    cmp #5
    bne @interact
    jmp reach_exit
@interact:
    lda pad_new
    and #PAD_A
    beq @ents
    jsr check_interact
@ents:
    jsr update_entities
    jmp draw_sprites

check_interact:
    ; Check 4 cardinal probes around the player for NPC (8) or Door (6), guarding 8-bit wraparound.
    lda px_lo
    clc
    adc #20
    bcs @p_left
    sta qx_lo
    lda py
    clc
    adc #8
    sta qy
    jsr try_interact
@p_left:
    lda px_lo
    sec
    sbc #4
    bcc @p_down
    sta qx_lo
    lda py
    clc
    adc #8
    sta qy
    jsr try_interact
@p_down:
    lda py
    clc
    adc #20
    bcs @p_up
    sta qy
    lda px_lo
    clc
    adc #8
    sta qx_lo
    jsr try_interact
@p_up:
    lda py
    sec
    sbc #4
    bcc @melee
    sta qy
    lda px_lo
    clc
    adc #8
    sta qx_lo
    jsr try_interact
@melee:
    ; Also defeat any enemy within melee range in current room.
    ldx #0
@e:
    lda e_alive,x
    beq @en
    lda e_room,x
    cmp room
    bne @en
    lda e_xlo,x
    sec
    sbc px_lo
    clc
    adc #20
    cmp #41
    bcs @en
    lda e_y,x
    sec
    sbc py
    clc
    adc #20
    cmp #41
    bcs @en
    lda #0
    sta e_alive,x
    txa
    pha
    ldx #2
    jsr add_score
    lda #SFX_ATTACK
    jsr play_sfx
    pla
    tax
@en:
    inx
    cpx #MAX_ENT
    bcc @e
    rts

try_interact:
    jsr class_at
    cmp #8
    beq @talk
    cmp #6
    beq @door
    rts
@talk:
    inc interact_cnt
    ldx #2
    jsr add_score
    lda #SFX_TALK
    jmp play_sfx
@door:
    lda keys
    beq @locked
    dec keys
    inc interact_cnt
    jsr queue_clear_tile
    lda #SFX_TALK
    jmp play_sfx
@locked:
    rts

update_entities:
    lda frame
    and #1
    bne @go
    rts
@go:
    ldx #0
@l:
    stx ent_i
    lda e_alive,x
    beq @next
    lda e_room,x
    cmp room
    bne @next
    lda e_dir,x
    bne @ml
    lda e_xlo,x
    clc
    adc #16
    bcs @turn
    sta qx_lo
    lda e_y,x
    clc
    adc #8
    sta qy
    jsr class_at
    jsr is_solid
    ldx ent_i
    bcs @turn
    inc e_xlo,x
    jmp @hit
@ml:
    lda e_xlo,x
    sec
    sbc #1
    bcc @turn
    sta qx_lo
    lda e_y,x
    clc
    adc #8
    sta qy
    jsr class_at
    jsr is_solid
    ldx ent_i
    bcs @turn
    dec e_xlo,x
    jmp @hit
@turn:
    lda e_dir,x
    eor #1
    sta e_dir,x
@hit:
    lda invuln
    bne @next
    lda e_xlo,x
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
    bcs @r
    jmp @l
@r:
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
    lda #90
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
    ; Key icon + count
    lda #11
    sta oam,y
    sta oam+4,y
    lda #SPR_KEY
    sta oam+1,y
    lda keys
    clc
    adc #$30
    sta oam+5,y
    lda #2
    sta oam+2,y
    sta oam+6,y
    lda #160
    sta oam+3,y
    lda #170
    sta oam+7,y
    ; Heart + lives
    lda #11
    sta oam+8,y
    sta oam+12,y
    lda #SPR_HEART
    sta oam+9,y
    lda lives
    clc
    adc #$30
    sta oam+13,y
    lda #2
    sta oam+10,y
    sta oam+14,y
    lda #208
    sta oam+11,y
    lda #218
    sta oam+15,y
    tya
    clc
    adc #16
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
    lda state
    cmp #ST_DYING
    bne @chk_inv
    lda frame
    and #4
    bne @ents
    jmp @player
@chk_inv:
    lda invuln
    beq @player
    lda frame
    and #2
    bne @ents
@player:
    lda px_lo
    sta tmp
    lda py
    sta tmp+1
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
    lda e_room,x
    cmp room
    bne @en
    lda e_xlo,x
    sta tmp
    lda e_y,x
    sta tmp+1
    ldy #SPR_ENEMY
    lda frame
    and #16
    beq @ef
    ldy #SPR_ENEMY_B
@ef:
    sty tmp+2
    lda e_dir,x
    beq @eright
    lda #$01
    bne @eattr
@eright:
    lda #$41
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

.segment "RODATA"
STR_PRESS: .byte "PRESS START", 0
STR_CLEAR: .byte "LEVEL CLEAR!", 0
STR_WIN:   .byte "YOU WIN!", 0
STR_OVER:  .byte "GAME OVER", 0
STR_SCORE: .byte "SCORE "
STR_PAUSE: .byte "PAUSE"

; Decorative title-screen torch sconces ($EC), arch pillars ($ED/$EF), and doorway ($EE)
TITLE_DECOR_HI: .byte $21, $21, $21, $21, $21, $21, $21, $21, $21, $21, $22, $22, $22, $22, $00
TITLE_DECOR_LO: .byte $45, $5A, $65, $7A, $85, $9A, $A5, $BA, $0E, $11, $0E, $11, $0F, $10
TITLE_DECOR_T:  .byte $EC, $EC, $ED, $ED, $EF, $EF, $EF, $EF, $ED, $ED, $EF, $EF, $EE, $EE

SFX_TABLE:
    .byte $04, $98, $8A, $70, $20
    .byte $04, $98, $89, $60, $10
    .byte $0C, $1F, $00, $04, $10
    .byte $00, $9F, $B2, $40, $B0
    .byte $04, $98, $AB, $00, $42

; NTSC APU note table (0=rest, 1..27: C3, D3, Eb3, E3..G5)
NOTE_LO:
    .byte $00, $56, $F9, $CE, $A6, $80, $3A, $1A, $FB, $DF, $C4, $AB, $7C, $67
    .byte $52, $3F, $2D, $1C, $0C, $FD, $EF, $E1, $D5, $BD, $B3, $A9, $9F, $8E
NOTE_HI:
    .byte $00, $03, $02, $02, $02, $02, $02, $02, $01, $01, $01, $01, $01, $01
    .byte $01, $01, $01, $01, $01, $00, $00, $00, $00, $00, $00, $00, $00, $00

; 32-step mysterious D-Dorian dungeon theme (~112 BPM @ 10 frames/step)
BGM_LEAD:
    .byte 12,  0, 15,  0, 19,  0, 17, 15, 14,  0, 12,  0,  0,  0, 14,  0
    .byte 15,  0, 19,  0, 22,  0, 20, 19, 17,  0, 15, 14, 12,  0,  0,  0
BGM_HARM:
    .byte  2,  0,  5,  0,  8,  0,  5,  0,  2,  0,  5,  0,  8,  0,  5,  0
    .byte  1,  0,  4,  0,  6,  0,  4,  0,  2,  0,  5,  0,  8,  0,  0,  0
BGM_BASS:
    .byte  2,  0,  0,  2,  0,  0,  2,  0,  1,  0,  0,  1,  0,  0,  1,  0
    .byte  9,  0,  0,  9,  0,  0,  8,  0,  2,  0,  0,  2,  0,  0,  8,  0
BGM_DRUM:
    .byte  1,  0,  3,  0,  2,  0,  3,  0,  1,  0,  3,  0,  2,  0,  3,  3
    .byte  1,  0,  3,  0,  2,  0,  3,  0,  1,  0,  3,  3,  2,  0,  3,  0

JINGLE_WIN:
    .byte 12, 15, 19, 22, 23, $FF
JINGLE_DIE:
    .byte 15, 14, 12,  8, $FF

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
