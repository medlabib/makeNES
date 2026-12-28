; makeNES horizontal shoot-'em-up engine (NROM, UNROM 512 / mapper 30, or MMC3 / mapper 4, ca65)
; Scrolling space backdrop, 8-way flight with diagonal normalization, A/B fire,
; destructible asteroids, weapon/shield pickups, drones/dive-bombers/cruisers/boss,
; alternating 2P, story/ending text, and 3-song 4-channel APU music with SFX ducking.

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

ST_TITLE = 0
ST_PLAY  = 1
ST_DYING = 2
ST_MSG   = 3
ST_PAUSE    = 4
ST_END      = 5
ST_CUTSCENE = 6

MAX_ENT   = 4
MAX_PB    = 4
MAX_EB    = 4
MAX_VFX   = 2

SPR_PLAYER   = $80
SPR_PLAYER_B = $84
SPR_ENEMY    = $88
SPR_ENEMY_B  = $8C
SPR_HEART    = $90
SPR_BP       = $91
SPR_BE       = $92
SPR_BOOM0    = $A0
SPR_BOOM1    = $A4
SPR_PWR      = $AA
SPR_PIP      = $AC
SPR_SHIELD   = $AE
SPR_CURSOR   = $AF
SPR_BOSS     = $B0
SPR_BOSS_B   = $B4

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
mus_ptr:     .res 2
pal_ptr:     .res 2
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
q_col:       .res 1
q_row:       .res 1
oam_i:       .res 1
ent_i:       .res 1
ent_rot:     .res 1
ent_cnt:     .res 1
sfx_t:       .res 1
sfx_p1_t:    .res 1
sfx_p2_t:    .res 1
sfx_noise_t: .res 1
cur_song:    .res 1
mus_idx:     .res 1
mus_t:       .res 1
p1_env:      .res 1
p2_env:      .res 1
jingle_mode: .res 1
jingle_idx:  .res 1
fade_level:  .res 1
fade_t:      .res 1
fade_dirty:  .res 1
shimmer_t:   .res 1
hitstop:     .res 1
weapon_lvl:  .res 1
shield:      .res 1
pwr_alive:   .res 1
pwr_x:       .res 1
pwr_y:       .res 1
kill_cnt:    .res 1
boss_idx:    .res 1
boss_pending: .res 1            ; retry the current spawn before scrolling farther
two_player:  .res 1
cur_player:  .res 1
prev_thous:  .res 1
vfx_t:       .res MAX_VFX
vfx_x:       .res MAX_VFX
vfx_y:       .res MAX_VFX
score:       .res 4
hiscore:     .res 4
dlg_ptr:     .res 2
dlg_more:    .res 1
cut_idx:     .res 1
; Two scanline counters per byte. Include the tail of a sprite at OAM Y=238.
line_counts: .res 123
sprite_drops: .res 1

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
patch_hi: .res 4
patch_lo: .res 4
patch_t:  .res 4
e_alive:  .res MAX_ENT
e_x:      .res MAX_ENT
e_y:      .res MAX_ENT
e_cd:     .res MAX_ENT
e_type:   .res MAX_ENT
e_hp:     .res MAX_ENT
e_flash:  .res MAX_ENT
pb_alive: .res MAX_PB
pb_x:     .res MAX_PB
pb_y:     .res MAX_PB
pb_vy:    .res MAX_PB
eb_alive: .res MAX_EB
eb_x:     .res MAX_EB
eb_y:     .res MAX_EB
eb_vy:    .res MAX_EB
str_buf:  .res 16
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
    jsr read_pad
    lda fade_level
    beq @no_fade
    dec fade_t
    bne @no_fade
    lda #2
    sta fade_t
    dec fade_level
    lda #1
    sta fade_dirty
@no_fade:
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
    lda hitstop
    beq @go_play
    dec hitstop
    jsr draw_sprites
    jmp @done
@go_play:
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
    jmp @done
@not_pause:
    cmp #ST_DYING
    bne @not_die
    jsr dying_frame
    jmp @done
@not_die:
    cmp #ST_END
    bne @not_end
    jsr draw_title_sprite
    jmp @wait_start
@not_end:
    cmp #ST_CUTSCENE
    bne @not_cut
    jsr cutscene_tick
    jmp @done
@not_cut:
    cmp #ST_TITLE
    bne @msg_chk
    lda pad_new
    and #PAD_SELECT
    beq @t_spr
    lda two_player
    eor #1
    sta two_player
@t_spr:
.ifdef MAPPER_4
    jsr sram_continue_pressed
    bcc @draw_title
    jsr resume_checkpoint
    jmp @done
@draw_title:
.endif
    jsr draw_title_sprite
    jmp @wait_start
@msg_chk:
    lda next_state
    cmp #2
    bne @wait_start
    lda pad_new
    and #PAD_SELECT
    beq @wait_start
    jsr goto_title
    jmp @done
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
    lda col_flag
    bne @skip_pal
    lda patch_n
    bne @skip_pal
    lda fade_dirty
    beq @try_shim
    jsr apply_fade_pal
    jmp @skip_pal
@try_shim:
    lda state
    cmp #ST_PLAY
    bne @skip_pal
    lda fade_level
    bne @skip_pal
    inc shimmer_t
    lda shimmer_t
    and #$0F
    bne @skip_pal
    lda PPUSTATUS
    lda #$3F
    sta PPUADDR
    lda #$0D
    sta PPUADDR
    lda shimmer_t
    and #$10
    beq @sh_a
    lda #$31
    jmp @sh_w
@sh_a:
    ldy #13
    lda (pal_ptr),y
@sh_w:
    sta PPUDATA
@skip_pal:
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
nmi_return:
    rti

apply_fade_pal:
    lda fade_level
    asl
    asl
    asl
    asl
    sta nmi_tmp
    lda PPUSTATUS
    lda #$3F
    sta PPUADDR
    lda #0
    sta PPUADDR
    ldy #0
@fl:
    lda (pal_ptr),y
    sec
    sbc nmi_tmp
    bcs @ok
    lda #$0F
@ok:
    cmp #$0D
    bne @ok2
    lda #$0F
@ok2:
    sta PPUDATA
    iny
    cpy #32
    bne @fl
    lda #0
    sta fade_dirty
    rts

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
@pl:
    cpx patch_n
    bcs @pd
    lda patch_hi,x
    sta PPUADDR
    lda patch_lo,x
    sta PPUADDR
    lda patch_t,x
    sta PPUDATA
    inx
    bne @pl
@pd:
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

wait_frame:
    lda #1
frame_wait_ready:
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

load_level_palette:
    tax
    lda LVL_PAL_LO,x
    sta ptr
    sta pal_ptr
    lda LVL_PAL_HI,x
    sta ptr+1
    sta pal_ptr+1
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
    ldx #0
    lda state
    cmp #ST_PLAY
    bne @rp
    lda two_player
    beq @rp
    ldx cur_player
@rp:
    lda #1
    sta JOY1
    sta pad
    lsr a
    sta JOY1
@l:
    lda JOY1,x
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
    lda frame
    and #1
    bne @no_env
    lda sfx_p1_t
    bne @env2
    ldx p1_env
    cpx #5
    bcs @env2
    inx
    stx p1_env
    lda ENV_LEAD,x
    sta $4000
@env2:
    lda sfx_p2_t
    bne @no_env
    ldx p2_env
    cpx #3
    bcs @no_env
    inx
    stx p2_env
    lda ENV_HARM,x
    sta $4004
@no_env:
    dec mus_t
    beq @tick
    rts
@tick:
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
    beq @m_rest
    tay
    lda #0
    sta p1_env
    lda ENV_LEAD
    sta $4000
    lda #$08
    sta $4001
    lda NOTE_LO,y
    sta $4002
    lda NOTE_HI,y
    sta $4003
    jmp @harm
@m_rest:
    lda #5
    sta p1_env
    lda #$30
    sta $4000
@harm:
    ldx cur_song
    lda sfx_p2_t
    bne @bass
    lda SONG_HARM_LO,x
    sta mus_ptr
    lda SONG_HARM_HI,x
    sta mus_ptr+1
    ldy mus_idx
    lda (mus_ptr),y
    beq @h_rest
    tay
    lda #0
    sta p2_env
    lda ENV_HARM
    sta $4004
    lda #$08
    sta $4005
    lda NOTE_LO,y
    sta $4006
    lda NOTE_HI,y
    sta $4007
    jmp @bass
@h_rest:
    lda #3
    sta p2_env
    lda #$30
    sta $4004
@bass:
    ldx cur_song
    lda SONG_BASS_LO,x
    sta mus_ptr
    lda SONG_BASS_HI,x
    sta mus_ptr+1
    ldy mus_idx
    lda (mus_ptr),y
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
    ldx cur_song
    lda sfx_noise_t
    bne @adv
    lda SONG_DRUM_LO,x
    sta mus_ptr
    lda SONG_DRUM_HI,x
    sta mus_ptr+1
    ldy mus_idx
    lda (mus_ptr),y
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
    inc mus_idx
    lda mus_idx
    and #$3F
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
    ldx jingle_idx
    lda jingle_mode
    cmp #1
    beq @win
    cmp #3
    beq @oneup
    lda #9
    sta mus_t
    lda JINGLE_DIE,x
    jmp @play_j
@win:
    lda #6
    sta mus_t
    lda JINGLE_WIN,x
    jmp @play_j
@oneup:
    lda #5
    sta mus_t
    lda JINGLE_1UP,x
@play_j:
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
    ldx #0
@hcp:
    lda STR_HI,x
    beq @hd
    sta str_buf,x
    inx
    bne @hcp
@hd:
    ldy #0
@hdl:
    lda hiscore,y
    clc
    adc #$30
    sta str_buf,x
    inx
    iny
    cpy #4
    bne @hdl
    lda #0
    sta str_buf,x
    lda #<str_buf
    sta ptr
    lda #>str_buf
    sta ptr+1
    lda #2
    jsr print_center
    lda #<STR_PRESS
    sta ptr
    lda #>STR_PRESS
    sta ptr+1
    lda #18
    jsr print_center
    lda #<STR_1P
    sta ptr
    lda #>STR_1P
    sta ptr+1
    lda #20
    jsr print_center
    lda #<STR_2P
    sta ptr
    lda #>STR_2P
    sta ptr+1
    lda #21
    jsr print_center
    lda #0
    sta fade_level
    sta fade_dirty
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
    lda #120
    sta tmp
    lda state
    cmp #ST_END
    bne @y_title
    lda #176
    jmp @y_ok
@y_title:
    lda #110
@y_ok:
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
    jsr draw16
    lda state
    cmp #ST_TITLE
    bne @r
    ldy oam_i
    lda two_player
    beq @c1
    lda #167
    jmp @cw
@c1:
    lda #159
@cw:
    sta oam,y
    lda #SPR_CURSOR
    sta oam+1,y
    lda #2
    sta oam+2,y
    lda #88
    sta oam+3,y
    tya
    clc
    adc #4
    sta oam_i
@r:
    rts

show_message:
    jsr ppu_off
    lda #$FF
    jsr clear_nt
    lda msg_ptr
    sta ptr
    lda msg_ptr+1
    sta ptr+1
    lda #10
    jsr print_center
    jsr print_score_line
    lda next_state
    cmp #2
    beq @cont_msg
    lda #<STR_PRESS
    sta ptr
    lda #>STR_PRESS
    sta ptr+1
    lda #19
    jsr print_center
    jmp @md
@cont_msg:
    lda #<STR_CONT
    sta ptr
    lda #>STR_CONT
    sta ptr+1
    lda #18
    jsr print_center
    lda #<STR_SEL
    sta ptr
    lda #>STR_SEL
    sta ptr+1
    lda #20
    jsr print_center
@md:
    lda #ST_MSG
    sta state
    jmp screen_common

print_score_line:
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
    lda #14
    jmp print_center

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
    jsr print_score_line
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
    sta fade_level
    sta fade_dirty
    jsr hide_sprites
    jmp ppu_on

.ifdef MAPPER_4
; Restore the saved stage and flags, then initialise a fresh attempt.
resume_checkpoint:
    lda #0
    sta cur_player
    sta weapon_lvl
    sta shield
    sta shots_fired
    lda #START_LIVES
    sta lives
    jmp start_level
.endif

start_pressed:
    lda state
    cmp #ST_TITLE
    beq @new_g
    cmp #ST_END
    beq @title
    lda next_state
    cmp #2
    beq @cont
    cmp #1
    beq @go_lvl
@title:
    jmp goto_title
@new_g:
    lda #0
    sta level
    sta cur_player
    sta weapon_lvl
    sta shield
    jsr clear_story_flags
    lda #START_LIVES
    sta lives
    lda #0
    sta score
    sta score+1
    sta score+2
    sta score+3
    sta shots_fired
    jsr try_start_intro_cutscene
    bcc @go_lvl
    rts
@cont:
    lda #START_LIVES
    sta lives
    lda #0
    sta score
    sta score+1
    sta score+2
    sta score+3
    sta shots_fired
@go_lvl:
    jmp start_level

start_level:
    jsr ppu_off
.ifdef MAPPER_4
    jsr sram_save
.endif
    lda level
    jsr load_level_palette
    lda #0
    jsr clear_nt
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
    lda #3
    sta fade_level
    lda #2
    sta fade_t
    lda #1
    sta fade_dirty
    lda #$FF
    sta boss_idx
.ifdef STAGE_SONGS
    ldx level
    lda LVL_SONG,x
.else
    lda level
    and #1
.endif
    sta cur_song
    lda #0
    sta px_hi
    sta px_sub
    sta py_sub
    sta cam_lo
    sta cam_hi
    sta spawn_idx
    sta boss_pending
.ifdef START_SHIELD
    lda #1
    sta shield
    lda #0
.endif
    sta sprite_drops
    sta fire_cd
    sta invuln
    sta col_flag
    sta patch_n
    sta next_col
    sta kill_cnt
    sta pwr_alive
    sta hitstop
    sta p1_env
    sta p2_env
    sta mus_idx
    sta jingle_mode
    sta sfx_p1_t
    sta sfx_p2_t
    sta sfx_noise_t
    lda #1
    sta mus_t
    ldx #MAX_VFX-1
    lda #0
@cv:
    sta vfx_t,x
    dex
    bpl @cv
    ldx #MAX_ENT-1
@ce:
    sta e_alive,x
    sta e_flash,x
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
    cmp #4
    bcs @use_mt
    cpy #3
    bne @use_mt
    lda next_col
    and #$0F
    cmp #10
    beq @sp_mt
    cmp #11
    beq @sp_mt
    lda mtA,x
@use_mt:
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
    ; Ordinary wave spawns are best effort. Keep a boss in the stream
    ; until a slot opens so the camera cannot carry us past the fight.
    iny
    lda (ent_ptr),y
    and #$E0
    cmp #$20
    bne @skip
    lda #1
    sta boss_pending
    rts
@got:
    lda #240
    sta e_x,x
    iny
    lda (ent_ptr),y
    pha
    and #$E0
    sta e_type,x
    pla
    and #$0F
    asl
    asl
    asl
    asl
    sta e_y,x
    lda #1
    sta e_alive,x
    sta e_hp,x
    lda #0
    sta e_flash,x
    lda #40
    sta e_cd,x
    lda e_type,x
    cmp #$40
    bne @chk_b
    lda #3
    sta e_hp,x
    jmp @skip
@chk_b:
    cmp #$20
    bne @skip
.ifdef BOSS_HP
    lda #BOSS_INITIAL_TICKS
    sta e_cd,x
    lda #BOSS_HP
    sta e_hp,x
    stx boss_idx
.else
    lda #8
    sta e_hp,x
    stx boss_idx
.endif
    lda #2
    sta cur_song
    lda #0
    sta boss_pending
    sta mus_idx
    lda #1
    sta mus_t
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
    lda #SH_SPD_INT
    sta tmp+1
    lda pad
    and #(PAD_L | PAD_R)
    beq @spd_ok
    lda pad
    and #(PAD_U | PAD_D)
    beq @spd_ok
    lda #SH_DIAG_SUB
    sta tmp
    lda #SH_DIAG_INT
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
    ; Check asteroid collision at ship center (cam + px_lo + 8, py + 8)
    lda invuln
    bne @sc_mv
    lda px_lo
    clc
    adc #8
    sta tmp
    lda #0
    adc #0
    sta tmp+1
    lda cam_lo
    clc
    adc tmp
    sta tmp
    lda cam_hi
    adc tmp+1
    sta tmp+1
    lda py
    clc
    adc #8
    jsr get_mt_px
    cmp #4
    bne @sc_mv
    jsr hurt_player
    lda state
    cmp #ST_PLAY
    bne @upd_only
@sc_mv:
    ; Keep combat running while the camera waits. build_column has already
    ; advanced next_col, so retry only through the last streamed column.
    lda boss_pending
    beq @check_boss
    dec next_col
    jsr spawn_check
    inc next_col
    jmp @upd
@check_boss:
    lda boss_idx
    cmp #$FF
    beq @chk_max
    tax
    lda e_alive,x
    bne @hold_sc
@chk_max:
    lda cam_lo
    cmp maxcam_lo
    lda cam_hi
    sbc maxcam_hi
    bcs @at_end
    inc cam_lo
    bne @stream
    inc cam_hi
    jmp @stream
@at_end:
    jmp reach_exit
@hold_sc:
    jmp @upd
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
    jsr update_powerup
    jsr update_vfx
    jsr update_enemies
    lda state
    cmp #ST_PLAY
    bne @skip_draw
@upd_only:
    jmp draw_sprites
@skip_draw:
    rts

; Inputs: tmp/tmp+1 = world X (16-bit), A = world Y -> returns mt in A, sets q_col/q_row
get_mt_px:
    cmp #240
    bcs @none
    lsr
    lsr
    lsr
    lsr
    sta q_row
    lda tmp+1
    asl
    asl
    asl
    asl
    sta q_col
    lda tmp
    lsr
    lsr
    lsr
    lsr
    ora q_col
    sta q_col
    cmp level_cols
    bcs @none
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
@none:
    lda #0
    rts

clear_mt_at:
    lda q_col
    jsr col_ptr
    lda q_row
    lsr
    tay
    lda (ptr),y
    bcc @even
    and #$0F
    jmp @st
@even:
    and #$F0
@st:
    sta (ptr),y
    rts

queue_space_patch:
    lda patch_n
    bne @done
    lda q_col
    sta tmp
    lda q_row
    sta tmp+1
    jsr compute_space_tiles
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
    lda tmp
    sta patch_hi
    sta patch_hi+1
    sta patch_hi+2
    sta patch_hi+3
    lda tmp+1
    sta patch_lo
    ora #1
    sta patch_lo+1
    lda tmp+2
    sta patch_lo+2
    ora #1
    sta patch_lo+3
    lda str_buf
    sta patch_t
    lda str_buf+1
    sta patch_t+1
    lda str_buf+2
    sta patch_t+2
    lda str_buf+3
    sta patch_t+3
    lda #4
    sta patch_n
@done:
    rts

spawn_vfx:
    ; tmp=x, tmp+1=y
    ldy #0
@f:
    lda vfx_t,y
    beq @got
    iny
    cpy #MAX_VFX
    bne @f
    ldy #0
@got:
    lda #12
    sta vfx_t,y
    lda tmp
    sta vfx_x,y
    lda tmp+1
    sta vfx_y,y
    rts

update_vfx:
    ldx #0
@l:
    lda vfx_t,x
    beq @n
    dec vfx_t,x
@n:
    inx
    cpx #MAX_VFX
    bne @l
    rts

maybe_drop_pwr:
    ; tmp=x, tmp+1=y; drop if pwr_alive==0 and (A!=0 or kill_cnt&3==0)
    pha
    lda pwr_alive
    beq @chk
    pla
    rts
@chk:
    pla
    bne @drop
    lda kill_cnt
    and #3
    beq @drop
    rts
@drop:
    lda #1
    sta pwr_alive
    lda tmp
    sta pwr_x
    lda tmp+1
    sta pwr_y
    rts

update_powerup:
    lda pwr_alive
    bne @on
    rts
@on:
    dec pwr_x
    bne @col
    lda #0
    sta pwr_alive
    rts
@col:
    lda pwr_x
    sec
    sbc px_lo
    clc
    adc #7
    cmp #23
    bcs @r
    lda pwr_y
    sec
    sbc py
    clc
    adc #7
    cmp #23
    bcs @r
    lda #0
    sta pwr_alive
    lda weapon_lvl
    cmp #2
    bcs @shld
    inc weapon_lvl
    jmp @fx
@shld:
    lda #1
    sta shield
@fx:
    ldx #2
    jsr add_score
    lda #SFX_WIN
    jmp play_sfx
@r:
    rts

spawn_pb_one:
    ; A = vy (-1, 0, +1)
    sta tmp+3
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
    lda tmp+3
    sta pb_vy,x
    inc shots_fired
    rts

spawn_player_bullet:
    lda #0
    jsr spawn_pb_one
    lda weapon_lvl
    beq @cd0
    cmp #1
    beq @cd1
    lda #$FF
    jsr spawn_pb_one
    lda #1
    jsr spawn_pb_one
    lda #FIRE_CD_SPREAD
    jmp @set_cd
@cd1:
    lda #FIRE_CD_RAPID
    jmp @set_cd
@cd0:
    lda #FIRE_CD
@set_cd:
    sta fire_cd
    lda #SFX_SHOT
    jmp play_sfx

update_bullets:
    ldx #0
@p:
    lda pb_alive,x
    bne @p_on
    jmp @pn
@p_on:
    lda pb_x,x
    clc
    adc #4
    cmp #248
    bcc @px_ok
    jmp @pkill
@px_ok:
    sta pb_x,x
    lda pb_y,x
    clc
    adc pb_vy,x
    cmp #24
    bcc @pkill
    cmp #216
    bcs @pkill
    sta pb_y,x
    ; Check player bullet vs destructible asteroid (mt==4)
    stx ent_i
    lda pb_x,x
    clc
    adc #4
    sta tmp
    lda #0
    adc #0
    sta tmp+1
    lda cam_lo
    clc
    adc tmp
    sta tmp
    lda cam_hi
    adc tmp+1
    sta tmp+1
    lda pb_y,x
    clc
    adc #4
    jsr get_mt_px
    ldx ent_i
    cmp #4
    bne @pn
    lda #0
    sta pb_alive,x
    lda pb_x,x
    sta tmp
    lda pb_y,x
    sta tmp+1
    jsr spawn_vfx
    jsr clear_mt_at
    jsr queue_space_patch
    inc kill_cnt
    ldx ent_i
    lda pb_x,x
    sta tmp
    lda pb_y,x
    sta tmp+1
    lda #0
    jsr maybe_drop_pwr
    ldx #2
    jsr add_score
    ldx #2
    jsr add_score
    lda #SFX_HIT
    jsr play_sfx
    ldx ent_i
    jmp @pn
@pkill:
    lda #0
    sta pb_alive,x
@pn:
    inx
    cpx #MAX_PB
    beq @eb_start
    jmp @p
@eb_start:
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
    lda eb_y,x
    clc
    adc eb_vy,x
    cmp #16
    bcc @ekill
    cmp #224
    bcs @ekill
    sta eb_y,x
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

damage_ent:
    lda e_x,x
    sta tmp
    lda e_y,x
    sta tmp+1
    dec e_hp,x
    beq @dead
    lda #12
    sta e_flash,x
    lda #2
    sta hitstop
    stx ent_i
    jsr spawn_vfx
    lda #SFX_HIT
    jsr play_sfx
    ldx ent_i
    rts
@dead:
    lda #0
    sta e_alive,x
    lda #2
    sta hitstop
    inc kill_cnt
    stx ent_i
    jsr spawn_vfx
    ldx ent_i
.ifndef DROP_ON_KILL
    lda e_type,x
    cmp #$40
    beq @guar_drop
    lda #0
    jmp @md
@guar_drop:
.endif
    lda #1
@md:
    jsr maybe_drop_pwr
    ldx #2
    jsr add_score
    ldx #2
    jsr add_score
    lda #SFX_HIT
    jsr play_sfx
    ldx ent_i
    lda e_type,x
    cmp #$20
    bne @dr
    lda #$FF
    sta boss_idx
    ldx #0
    jsr add_score
    jmp reach_exit
@dr:
    rts

update_enemies:
    ldx #0
@l:
    lda e_alive,x
    bne @alive
    jmp @next
@alive:
    lda e_flash,x
    beq @no_fl
    dec e_flash,x
@no_fl:
    lda e_type,x
    cmp #$20
    beq @boss_ai
    cmp #$80
    beq @dive_ai
    cmp #$40
    beq @hvy_ai
    ; $00: Sine saucer
    dec e_x,x
    beq @despawn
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
    jmp @shoot
@despawn:
    lda #0
    sta e_alive,x
    jmp @next
@dive_ai:
    dec e_x,x
    beq @despawn
    dec e_x,x
    beq @despawn
    lda frame
    and #1
    beq @shoot
    lda e_y,x
    cmp py
    beq @shoot
    bcc @d_dn
    dec e_y,x
    jmp @shoot
@d_dn:
    inc e_y,x
    jmp @shoot
@hvy_ai:
    lda frame
    and #1
    beq @shoot
    dec e_x,x
    beq @despawn
    jmp @shoot
@boss_ai:
    lda e_x,x
    cmp #196
    bcc @b_bob
    beq @b_bob
    dec e_x,x
@b_bob:
    lda frame
    and #32
    beq @bu
    lda e_y,x
    cmp #180
    bcs @shoot
    inc e_y,x
    jmp @shoot
@bu:
    lda e_y,x
    cmp #44
    bcc @shoot
    dec e_y,x
@shoot:
    dec e_cd,x
    bne @pcol
    lda e_type,x
    cmp #$20
    beq @bs_fire
    cmp #$40
    beq @hv_fire
.ifdef STAGE_ENEMY_FIRE
    ldy level
    lda LVL_ENEMY_FIRE,y
    bne @reload_normal
.endif
    lda #90
.ifdef STAGE_ENEMY_FIRE
@reload_normal:
.endif
    sta e_cd,x
    lda #0
    jsr spawn_eb_vy
    jmp @pcol
@hv_fire:
.ifdef STAGE_ENEMY_FIRE
    ldy level
    lda LVL_ENEMY_FIRE,y
    bne @reload_heavy
.endif
    lda #70
.ifdef STAGE_ENEMY_FIRE
@reload_heavy:
.endif
    sta e_cd,x
    lda #$FF
    jsr spawn_eb_vy
    lda #1
    jsr spawn_eb_vy
    jmp @pcol
@bs_fire:
.ifdef BOSS_HP
    ldy e_hp,x
    lda BOSS_TICKS-1,y
.else
    lda #50
.endif
    sta e_cd,x
    lda #0
    jsr spawn_eb_vy
    lda #$FF
    jsr spawn_eb_vy
    lda #1
    jsr spawn_eb_vy
@pcol:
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
    stx ent_i
    jsr damage_ent
    ldx ent_i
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

spawn_eb_vy:
    sta tmp+3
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
    lda tmp+3
    sta eb_vy,y
    rts

hurt_player:
    lda shield
    beq @no_sh
    lda #0
    sta shield
    lda #60
    sta invuln
    lda #SFX_HIT
    jmp play_sfx
@no_sh:
    dec lives
    beq @die
    lda #0
    sta weapon_lvl
    lda #60
    sta invuln
    lda #SFX_DIE
    jmp play_sfx
@die:
    lda two_player
    beq @d_st
    lda cur_player
    eor #1
    sta cur_player
@d_st:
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
    lda #2
    sta next_state
    jmp show_message
@d:
    jmp draw_sprites

add_score:
    lda score
    sta prev_thous
    jsr @inc_d
    ldy #0
@hl:
    lda score,y
    cmp hiscore,y
    bcc @chk_1up
    bne @copy_hi
    iny
    cpy #4
    bne @hl
    jmp @chk_1up
@copy_hi:
    ldy #0
@chl:
    lda score,y
    sta hiscore,y
    iny
    cpy #4
    bne @chl
@chk_1up:
    lda score
    cmp prev_thous
    beq @d
    lda lives
    cmp #9
    bcs @d
    inc lives
    lda #3
    jmp start_jingle
@d:
    rts
@inc_d:
    inc score,x
    lda score,x
    cmp #10
    bcc @ir
    lda #0
    sta score,x
    dex
    bpl @inc_d
    lda #9
    sta score
    sta score+1
    sta score+2
    sta score+3
@ir:
    rts

reach_exit:
    ldx #0
    jsr add_score
    lda #1
    jsr start_jingle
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
    ; Stage "1-N" at y=21 (3 sprites) + weapon power pips ($AA) at y=21 x=16..24 (max 2 -> <=5 total)
    lda #21
    sta oam+8,y
    sta oam+12,y
    sta oam+16,y
    lda #'1'
    sta oam+9,y
    lda #'-'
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
    tay
    ldx #0
@wl:
    cpx weapon_lvl
    bcs @boss_bar
    lda #21
    sta oam,y
    lda #SPR_PWR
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
    cpx #2
    bne @wl
@boss_bar:
    ldx boss_idx
    cpx #$FF
    beq @hd
    lda e_alive,x
    beq @hd
    lda e_hp,x
    beq @hd
    sta tmp
    ldx #0
@bpl:
    lda #29
    sta oam,y
    lda #SPR_PIP
    sta oam+1,y
    lda #2
    sta oam+2,y
    txa
    asl
    asl
    asl
    clc
    adc #172
    sta oam+3,y
    iny
    iny
    iny
    iny
    inx
    cpx tmp
    bne @bpl
@hd:
    sty oam_i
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
    bne @pwr
    lda px_lo
    sta tmp
    lda py
    sta tmp+1
    ldy #SPR_PLAYER
    lda frame
.ifdef PLAYER_TICKS
    and #PLAYER_TICKS
.else
    and #4
.endif
    beq @ps
    ldy #SPR_PLAYER_B
@ps:
    sty tmp+2
    lda #0
    sta tmp+3
    jsr draw16
    lda shield
    beq @pwr
    ldy oam_i
    lda py
    clc
    adc #3
    sta oam,y
    lda #SPR_SHIELD
    sta oam+1,y
    lda #2
    sta oam+2,y
    lda px_lo
    clc
    adc #14
    sta oam+3,y
    tya
    clc
    adc #4
    sta oam_i
@pwr:
    lda pwr_alive
    beq @enemy_shots
    ldy oam_i
    lda pwr_y
    sec
    sbc #1
    sta oam,y
    lda #SPR_PWR
    sta oam+1,y
    lda #2
    sta oam+2,y
    lda pwr_x
    sta oam+3,y
    tya
    clc
    adc #4
    sta oam_i
@enemy_shots:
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
    lda e_type,x
    cmp #$20
    beq @eboss
    cmp #$80
    beq @edive
    cmp #$40
    beq @ehvy
    ldy #SPR_ENEMY
    lda frame
.ifdef ENEMY_TICKS
    and #ENEMY_TICKS
.else
    and #8
.endif
    beq @ef
    ldy #SPR_ENEMY_B
@ef:
    sty tmp+2
    lda #1
    jmp @efl
@edive:
    ldy #SPR_ENEMY
    lda frame
.ifdef ENEMY_TICKS
    and #ENEMY_TICKS
.else
    and #4
.endif
    beq @edf
    ldy #SPR_ENEMY_B
@edf:
    sty tmp+2
    lda #3
    jmp @efl
@ehvy:
    ldy #SPR_BOSS
    lda frame
.ifdef ENEMY_TICKS
    and #ENEMY_TICKS
.else
    and #16
.endif
    beq @ehf
    ldy #SPR_BOSS_B
@ehf:
    sty tmp+2
    lda #1
    jmp @efl
@eboss:
    ldy #SPR_BOSS
    lda frame
.ifdef ENEMY_TICKS
    and #ENEMY_TICKS
.else
    and #8
.endif
    beq @ebf
    ldy #SPR_BOSS_B
@ebf:
    sty tmp+2
    lda #3
@efl:
    sta tmp+3
    lda e_flash,x
    and #2
    beq @enofl
    lda #2
    sta tmp+3
@enofl:
    jsr draw16
@en:
    ldx ent_i
    inx
    cpx #MAX_ENT
    bne @nw
    ldx #0
@nw:
    dec ent_cnt
    beq @edone
    jmp @el
@edone:
    ; Preserve threats ahead of friendly shots and cosmetic explosions.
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
    ; VFX explosion pool
    ldx #0
@vl:
    lda vfx_t,x
    beq @vn
    lda vfx_x,x
    sta tmp
    lda vfx_y,x
    sta tmp+1
    lda vfx_t,x
    cmp #7
    bcc @vf1
    lda #SPR_BOOM0
    jmp @vd
@vf1:
    lda #SPR_BOOM1
@vd:
    sta tmp+2
    lda #2
    sta tmp+3
    stx ent_i
    jsr draw16
    ldx ent_i
@vn:
    inx
    cpx #MAX_VFX
    bne @vl

; Schedule visible tiles in OAM priority order. A tile must fit on all eight
; scanlines. Use the stored Y values (all sprites have the same +1 offset).
; Even Y occupies four whole bytes. Odd Y touches two half bytes at the ends.
limit_shooter_sprites:
    lda #0
    ldx #122
@clear:
    sta line_counts,x
    dex
    bpl @clear
    ldy #0
@tile:
    lda oam,y
    cmp #239
    bcc @visible
    jmp @next
@visible:
    lsr
    tax
    ; The middle three bytes always cover six complete scanlines.
    lda line_counts+1,x
    ora line_counts+2,x
    ora line_counts+3,x
    and #$88
    bne @full
    bcs @odd
    lda line_counts,x
    and #$88
    bne @full
    lda line_counts,x
    clc
    adc #$11
    sta line_counts,x
    jmp @middle
@odd:
    lda line_counts,x
    bmi @full
    lda line_counts+4,x
    and #$08
    bne @full
    inc line_counts+4,x
    lda line_counts,x
    clc
    adc #$10
    sta line_counts,x
@middle:
    ; No byte can carry because both counters were below eight.
    clc
    lda line_counts+1,x
    adc #$11
    sta line_counts+1,x
    lda line_counts+2,x
    adc #$11
    sta line_counts+2,x
    lda line_counts+3,x
    adc #$11
    sta line_counts+3,x
    jmp @next
@full:
    lda #$FF
    sta oam,y
    lda #1
    sta sprite_drops
@next:
    tya
    clc
    adc #4
    tay
    cpy oam_i
    bcs @done
    jmp @tile
@done:
    rts

.include "story_runtime.inc"
.include "mmc3_runtime.inc"

.segment "RODATA"
STR_PRESS:    .byte "PRESS START", 0
STR_CLEAR:    .byte "STAGE CLEAR!", 0
STR_WIN:      .byte "YOU WIN!", 0
STR_OVER:     .byte "GAME OVER", 0
STR_HI:       .byte "HI ", 0
STR_1P:       .byte "1P GAME", 0
STR_2P:       .byte "2P GAME", 0
STR_CONT:     .byte "START CONTINUE", 0
STR_SEL:      .byte "SELECT TITLE", 0
STR_CONGRATS: .byte "CONGRATULATIONS!", 0
STR_CREDITS:  .byte "MADE WITH MAKENES", 0
STR_SCORE:    .byte "SCORE "
STR_PAUSE:    .byte "PAUSE"

ENV_LEAD: .byte $97, $96, $95, $94, $93, $92
ENV_HARM: .byte $54, $53, $52, $51

SFX_TABLE:
    .byte $00, $98, $93, $30, $10
    .byte $0C, $1F, $00, $06, $18
    .byte $00, $9F, $B2, $40, $B0
    .byte $04, $98, $AB, $00, $42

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

