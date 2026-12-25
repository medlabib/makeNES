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
    jsr load_palette
    lda #$88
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
    sta patch_n
    sta col_flag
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
    rts

; queue blanking of metatile at q_col (global) / q_row on nametable 0
queue_clear_tile:
    jsr clear_mt
    lda patch_n
    cmp #5
    bcs @done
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
    lda #0
    sta patch_t,x
    sta patch_t+1,x
    sta patch_t+2,x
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
    lda #0
    sta moving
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
    adc #$80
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
    sbc #$80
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
    adc #$80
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
    sbc #$80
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
    pla
    tax
    lda #SFX_ATTACK
    jsr play_sfx
@en:
    inx
    cpx #MAX_ENT
    bne @e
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
    beq @r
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
    jmp kill_player
@next:
    inx
    cpx #MAX_ENT
    bne @l
@r:
    rts

kill_player:
    lda #ST_DYING
    sta state
    lda #90
    sta timer
    lda #SFX_DIE
    jmp play_sfx

dying_frame:
    dec timer
    bne @d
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
    cmp #ST_DYING
    bne @player
    lda frame
    and #4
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

SFX_TABLE:
    .byte $04, $98, $8A, $70, $20
    .byte $04, $98, $89, $60, $10
    .byte $0C, $1F, $00, $04, $10
    .byte $00, $9F, $B2, $40, $B0
    .byte $04, $98, $AB, $00, $42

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
