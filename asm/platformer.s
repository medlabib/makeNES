; NES Forge - platformer engine (NROM, ca65)
; Generated data comes from config.inc / data.inc / chr.bin.
; Frame model: main loop runs game logic and fills OAM + VRAM buffers;
; NMI only does OAM DMA, flushes the buffers and sets scroll.

.include "config.inc"           ; MIRRORING, NUM_LEVELS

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

PAD_A = $80
PAD_START = $10
PAD_L = $02
PAD_R = $01

ST_TITLE = 0
ST_PLAY  = 1
ST_DYING = 2
ST_MSG   = 3

MAX_ENT   = 6
GRAV      = $50
GRAV_HOLD = $28

SPR_PLAYER   = $80
SPR_PLAYER_B = $84
SPR_ENEMY    = $88
SPR_ENEMY_B  = $8C
SPR_HEART    = $90

SFX_JUMP    = 0
SFX_COLLECT = 1
SFX_STOMP   = 2
SFX_DIE     = 3
SFX_WIN     = 4

.segment "ZEROPAGE"
frame_done: .res 1
frame:      .res 1
lag_count:  .res 1
state:      .res 1
pad:        .res 1
pad_prev:   .res 1
pad_new:    .res 1
ctrl_sh:    .res 1
mask_sh:    .res 1
nmi_tmp:    .res 1
tmp:        .res 4
ptr:        .res 2
ent_ptr:    .res 2
msg_ptr:    .res 2
cam_lo:     .res 1
cam_hi:     .res 1
maxcam_lo:  .res 1
maxcam_hi:  .res 1
level_cols: .res 1
next_col:   .res 1
spawn_idx:  .res 1
px_sub:     .res 1
px_lo:      .res 1
px_hi:      .res 1
py_sub:     .res 1
py:         .res 1
vy_lo:      .res 1
vy_hi:      .res 1
on_ground:  .res 1
facing:     .res 1
moving:     .res 1
old_feet:   .res 1
lives:      .res 1
level:      .res 1
timer:      .res 1
next_state: .res 1
qx_lo:      .res 1
qx_hi:      .res 1
qy:         .res 1
q_col:      .res 1
q_row:      .res 1
oam_i:      .res 1
ent_i:      .res 1
ent_rot:    .res 1
ent_cnt:    .res 1
sfx_t:      .res 1
score:      .res 4              ; decimal digits, [0] = thousands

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
    jsr load_palette
    lda #$88                    ; NMI on, BG $0000, sprites $1000
    sta ctrl_sh
    jsr goto_title
main_loop:
    jsr read_pad
    lda state
    cmp #ST_PLAY
    bne @not_play
    jsr play_frame
    jmp @done
@not_play:
    cmp #ST_DYING
    bne @wait_start
    jsr dying_frame
    jmp @done
@wait_start:
    lda pad_new
    and #PAD_START
    beq @done
    jsr start_pressed
@done:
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

; A = sfx id; fire-and-forget APU register writes
play_sfx:
    sta sfx_t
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

; ---------------------------------------------------------------- screens
goto_title:
    jsr ppu_off
    lda #$FF
    jsr clear_nt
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
    jmp screen_common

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
    sta vy_lo
    sta vy_hi
    sta facing
    sta on_ground
    sta moving
    sta cam_lo
    sta cam_hi
    sta spawn_idx
    sta patch_n
    sta col_flag
    ldx #MAX_ENT-1
@ce:
    sta e_alive,x
    dex
    bpl @ce
    jsr update_camera
    jsr cam_col
    sta next_col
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

; q_col/q_row -> A = metatile id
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

; clear metatile at q_col/q_row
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

; qx_lo/qx_hi/qy -> A = collision class (0 empty,1 solid,2 platform,3 hazard,4 item,5 exit)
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

; build buffers for column next_col, spawn its entities, advance next_col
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
    asl
    asl
    asl
    asl
    sta e_y,x
    lda #1
    sta e_alive,x
    sta e_dir,x
@skip:
    inc spawn_idx
    jmp @loop

; ---------------------------------------------------------------- gameplay
play_frame:
    jsr player_move_x
    jsr player_move_y
    lda state
    cmp #ST_PLAY
    bne @r
    jsr player_tiles
    lda state
    cmp #ST_PLAY
    bne @r
    jsr update_camera
    jsr stream
    jsr update_entities
@r:
    jmp draw_sprites

dying_frame:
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

; A=1 if solid at qx, y = py+2 or py+13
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
    lda pad
    and #PAD_R
    beq @left
    lda #0
    sta facing
    lda #1
    sta moving
    lda px_sub
    clc
    adc #$80
    sta px_sub
    lda px_lo
    adc #1
    sta px_lo
    lda px_hi
    adc #0
    sta px_hi
    lda #13
    jsr set_qx
    jsr probe_side
    beq @r
    lda qx_lo
    and #$F0
    sec
    sbc #14
    sta px_lo
    lda qx_hi
    sbc #0
    sta px_hi
    lda #0
    sta px_sub
@r:
    rts
@left:
    lda pad
    and #PAD_L
    beq @r
    lda #1
    sta facing
    sta moving
    lda px_sub
    sec
    sbc #$80
    sta px_sub
    lda px_lo
    sbc #1
    sta px_lo
    lda px_hi
    sbc #0
    sta px_hi
    bcs @nounder
    lda #0
    sta px_lo
    sta px_hi
    sta px_sub
@nounder:
    lda px_lo
    cmp cam_lo
    lda px_hi
    sbc cam_hi
    bcs @camok
    lda cam_lo
    sta px_lo
    lda cam_hi
    sta px_hi
    lda #0
    sta px_sub
@camok:
    lda #2
    jsr set_qx
    jsr probe_side
    beq @r
    lda qx_lo
    and #$F0
    clc
    adc #14
    sta px_lo
    lda qx_hi
    adc #0
    sta px_hi
    lda #0
    sta px_sub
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
    beq @nojump
    lda pad_new
    and #PAD_A
    beq @nojump
    lda #$80
    sta vy_lo
    lda #0
    sta on_ground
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
    lda vy_hi
    bmi @up
    lda py
    cmp #240
    bcc @alive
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
    lda #3
    jsr set_qx
    jsr class_at
    cmp #1
    beq @bonk
    lda #12
    jsr set_qx
    jsr class_at
    cmp #1
    beq @bonk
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

player_tiles:
    lda #8
    jsr set_qx
    lda py
    clc
    adc #4
    sta qy
    jsr tile_event
    lda state
    cmp #ST_PLAY
    bne @r
    lda py
    clc
    adc #12
    sta qy
    jsr tile_event
@r:
    rts

tile_event:
    jsr class_at
    cmp #3
    bne @n3
    jmp kill_player
@n3:
    cmp #4
    bne @n4
    jmp collect
@n4:
    cmp #5
    bne @n5
    jmp reach_exit
@n5:
    rts

kill_player:
    lda #ST_DYING
    sta state
    lda #90
    sta timer
    lda #SFX_DIE
    jmp play_sfx

collect:
    jsr clear_mt
    lda patch_n
    cmp #5
    bcs @score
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
    lda #0
    sta patch_t,x
    sta patch_t+1,x
    sta patch_t+2,x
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
    lda #SFX_WIN
    jsr play_sfx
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

; one-way camera following the player
update_camera:
    lda px_lo
    sec
    sbc #112
    sta tmp
    lda px_hi
    sbc #0
    sta tmp+1
    bcc @r
    lda maxcam_lo
    cmp tmp
    lda maxcam_hi
    sbc tmp+1
    bcs @inrange
    lda maxcam_lo
    sta tmp
    lda maxcam_hi
    sta tmp+1
@inrange:
    lda cam_lo
    cmp tmp
    lda cam_hi
    sbc tmp+1
    bcs @r
    lda tmp
    sta cam_lo
    lda tmp+1
    sta cam_hi
@r:
    rts

stream:
    lda col_flag
    bne @r
    jsr cam_col
    clc
    adc #17
    cmp next_col
    bcc @r
    jmp build_column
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

; A = signed offset -> qx = e_x + A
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

; carry set if wall at qx (y+8) or no floor at qx (y+16)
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
    bcc @collide
    lda #0
    sta e_alive,x
    rts
@ground:
    lda qy
    and #$F0
    sec
    sbc #16
    sta e_y,x
    lda frame
    and #1
    beq @collide
    lda e_dir,x
    bne @mleft
    lda #16
    jsr ent_qx
    jsr ent_blocked
    ldx ent_i
    bcs @turn
    inc e_xlo,x
    bne @collide
    inc e_xhi,x
    jmp @collide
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
    jmp @collide
@turn:
    lda e_dir,x
    eor #1
    sta e_dir,x
@collide:
    lda e_xlo,x
    clc
    adc #16
    sta tmp
    lda e_xhi,x
    adc #0
    sta tmp+1
    lda tmp
    cmp cam_lo
    lda tmp+1
    sbc cam_hi
    bcs @onscreen
    lda #0
    sta e_alive,x
    rts
@onscreen:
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
    lda vy_hi
    bmi @hurt
    ora vy_lo
    beq @hurt
    lda py
    clc
    adc #8
    cmp e_y,x
    bcs @hurt
    lda #0
    sta e_alive,x
    sta vy_lo
    lda #$FD
    sta vy_hi
    ldx #1
    jsr add_score
    lda #SFX_STOMP
    jmp play_sfx
@hurt:
    jmp kill_player
@r:
    rts

; ---------------------------------------------------------------- sprites
; tmp = x, tmp+1 = y, tmp+2 = tile (even), tmp+3 = attributes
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
    lda state
    cmp #ST_PLAY
    beq @go
    cmp #ST_DYING
    beq @go
    rts
@go:
    jsr hide_sprites
    jsr draw_hud
    lda state
    cmp #ST_DYING
    bne @player
    lda frame
    and #4
    bne @ents
@player:
    lda px_lo
    sec
    sbc cam_lo
    sta tmp
    lda py
    sta tmp+1
    ldy #SPR_PLAYER
    lda on_ground
    beq @sel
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
    inc ent_rot                 ; rotate draw order -> intentional flicker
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

; ---------------------------------------------------------------- data
.segment "RODATA"
STR_PRESS: .byte "PRESS START", 0
STR_CLEAR: .byte "LEVEL CLEAR!", 0
STR_WIN:   .byte "YOU WIN!", 0
STR_OVER:  .byte "GAME OVER", 0
STR_SCORE: .byte "SCORE "

; channel base, then 4 register values
SFX_TABLE:
    .byte $00, $98, $9A, $C0, $81   ; jump: pulse1 sweep up
    .byte $04, $98, $89, $60, $10   ; collect: pulse2 fast rise
    .byte $0C, $1F, $00, $05, $10   ; stomp: noise burst
    .byte $00, $9F, $B2, $40, $B0   ; die: pulse1 sweep down
    .byte $04, $98, $AB, $00, $42   ; win: pulse2 long rise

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
