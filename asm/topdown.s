; makeNES top-down adventure engine (NROM, UNROM 512 / mapper 30, or MMC3 / mapper 4, ca65)
; 2D multi-room grids (ROOM_COLS), 4/8-way movement with diagonal normalization,
; directional sword slash, bordered NPC dialog, chests, keys, locked doors,
; patrollers/wisps/guards/boss, alternating 2P, story/ending text, and 3-song 4-channel APU music.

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

ST_TITLE  = 0
ST_PLAY   = 1
ST_DYING  = 2
ST_MSG    = 3
ST_PAUSE  = 4
ST_DIALOG   = 5
ST_END      = 6
ST_CUTSCENE = 7
.ifdef JRPG_NATIVE
ST_BATTLE = 8
.endif

; MAX_ENT is emitted in config.inc from the compiler's stage limit.
MAX_EB    = 2
.if START_LIVES > 5
HEAL_LIFE_CAP = START_LIVES
.else
HEAL_LIFE_CAP = 5
.endif
MAX_VFX   = 2

SPR_PLAYER     = $80
SPR_PLAYER_B   = $84
SPR_VEHICLE    = $9C
SPR_ENEMY      = $88
SPR_ENEMY_B    = $8C
SPR_HEART      = $90
SPR_ORB        = $92
SPR_KEY        = $93
SPR_BOOM0      = $A0
SPR_BOOM1      = $A4
SPR_SLASH_H    = $A8
SPR_SLASH_V    = $A9
SPR_HEART_DROP = $AB
SPR_PIP        = $AC
SPR_CURSOR     = $AF
SPR_BOSS       = $B0
SPR_BOSS_B     = $B4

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
mus_ptr:      .res 2
pal_ptr:      .res 2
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
spd_int:      .res 1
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
fade_level:   .res 1
fade_dirty:   .res 1
fade_t:       .res 1
hitstop:      .res 1
cur_song:     .res 1
p1_env:       .res 1
p2_env:       .res 1
two_player:   .res 1
cur_player:   .res 1
prev_thous:   .res 1
atk_t:        .res 1
atk_x:        .res 1
atk_y:        .res 1
atk_dir:      .res 1
kill_cnt:     .res 1
drop_alive:   .res 1
drop_x:       .res 1
drop_y:       .res 1
drop_room:    .res 1
boss_idx:     .res 1
dlg_opened:   .res 1
npc_scored:   .res 1
dlg_ptr:      .res 2
dlg_more:     .res 1
cut_idx:      .res 1
score:        .res 4
.ifdef JRPG_NATIVE
battle_enemy: .res 1
battle_wins:  .res 1
battle_tonics: .res 1
battle_guard: .res 1
battle_turns: .res 1
.endif
.ifdef TACTICS_NATIVE
tactics_turns: .res 1
tactics_charge: .res 1
tactics_defending: .res 1
tactics_target_x: .res 1
tactics_target_y: .res 1
tactics_old_x: .res 1
tactics_old_y: .res 1
.endif
.ifdef RUNGUN_NATIVE
joy2_cur:     .res 1
rg_pad2_prev: .res 1
rg_pad2_new:  .res 1
rg_p2x:       .res 1
rg_p2y:       .res 1
rg_p2face:    .res 1
rg_p2hp:      .res 1
rg_p2inv:     .res 1
rg_old_x:     .res 1
rg_old_y:     .res 1
rg_save_x:    .res 1
rg_save_y:    .res 1
rg_weapon:    .res 2
rg_bullet_x:  .res 2
rg_bullet_y:  .res 2
rg_bullet_t:  .res 2
rg_bullet_dir: .res 2
rg_bullet_damage: .res 2
rg_bullet_speed: .res 2
rg_slot:      .res 1
rg_band_index: .res 1
rg_bands: .res 32
shots_fired:   .res 1
rg_shots_p2:   .res 1
.endif

.ifdef COLLECT_GOAL
items_left: .res 1
.endif
.ifdef VEHICLE
in_car:   .res 1
car_room: .res 1
car_x:    .res 1
car_y:    .res 1
.endif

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
e_type:   .res MAX_ENT
e_hp:     .res MAX_ENT
e_flash:  .res MAX_ENT
e_cd:     .res MAX_ENT
eb_alive: .res MAX_EB
eb_x:     .res MAX_EB
eb_y:     .res MAX_EB
eb_vx:    .res MAX_EB
eb_vy:    .res MAX_EB
vfx_t:    .res MAX_VFX
vfx_x:    .res MAX_VFX
vfx_y:    .res MAX_VFX
hiscore:  .res 4
str_buf:  .res 12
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
.ifdef RUNGUN_NATIVE
    jsr rungun_read_pad2
.endif
    ; Non-blocking palette fade-in tick
    lda fade_level
    beq @no_fade
    dec fade_t
    bne @no_fade
    lda #4
    sta fade_t
    dec fade_level
    lda #1
    sta fade_dirty
@no_fade:
    lda state
.ifdef JRPG_NATIVE
    cmp #ST_BATTLE
    bne @jrpg_no_battle
    jsr jrpg_battle_frame
    jmp @done
@jrpg_no_battle:
.endif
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
    jsr check_win_score
    jmp @done
@not_play:
    cmp #ST_PAUSE
    bne @not_pause
    lda pad_new
    and #PAD_START
    bne @unpause
    jmp @done
@unpause:
    lda #ST_PLAY
    sta state
    jmp @done
@not_pause:
    cmp #ST_DIALOG
    bne @not_dlg
    lda pad_new
    and #(PAD_A | PAD_B | PAD_START)
    bne @dlg_act
    jmp @done
@dlg_act:
    lda dlg_more
    beq @close_dlg
    jsr render_dialog_page
    jmp @done
@close_dlg:
    jsr ppu_off
    jsr draw_room
    lda #ST_PLAY
    sta state
    jsr draw_sprites
    jsr ppu_on
    jmp @done
@not_dlg:
    cmp #ST_CUTSCENE
    bne @not_cut
    jsr cutscene_tick
    jmp @done
@not_cut:
    cmp #ST_DYING
    bne @not_die
    jsr dying_frame
    jmp @done
@not_die:
    cmp #ST_TITLE
    bne @not_title
.ifndef JRPG_NATIVE
.ifndef TACTICS_NATIVE
    lda pad_new
    and #PAD_SELECT
    beq @tspr
    lda two_player
    eor #1
    sta two_player
@tspr:
.endif
.endif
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
    bne @chk_cont
    jsr draw_title_sprite
    jmp @wait_start
@chk_cont:
    cmp #ST_MSG
    bne @wait_start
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
    lda fade_dirty
    beq @chk_shim
    jsr apply_fade_pal
    jmp @do_scroll
@chk_shim:
    lda state
    cmp #ST_PLAY
    bne @do_scroll
    lda fade_level
    bne @do_scroll
    lda frame
    and #31
    bne @do_scroll
    lda PPUSTATUS
    lda #$3F
    sta PPUADDR
    lda #$09
    sta PPUADDR
    lda frame
    and #32
    beq @sh0
    ldy #10
    jmp @sh_w
@sh0:
    ldy #9
@sh_w:
    lda (pal_ptr),y
    sta PPUDATA
@do_scroll:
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
.ifndef RUNGUN_NATIVE
    lda state
    cmp #ST_PLAY
    bne @rp
    lda two_player
    beq @rp
    ldx cur_player
@rp:
.endif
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
    cmp #ST_DIALOG
    beq @play
    rts
@play:
    ; Software volume decay envelopes every 2 frames when channel is not SFX-ducked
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
    ; Pulse 1 melody (64-step pattern, 25% duty)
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
    ; Pulse 2 arpeggio harmony (12.5% duty)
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
    ; Triangle bass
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
    ; Noise drums (0=rest, 1=kick, 2=snare, 3=hat)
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
    lda #7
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
    ; HI 0000 on row 4
    ldx #0
@hc:
    lda STR_HI,x
    sta str_buf,x
    inx
    cpx #3
    bne @hc
    ldy #0
@hd:
    lda hiscore,y
    clc
    adc #$30
    sta str_buf,x
    inx
    iny
    cpy #4
    bne @hd
    lda #0
    sta str_buf,x
    lda #<str_buf
    sta ptr
    lda #>str_buf
    sta ptr+1
    lda #2
    jsr print_center
    jsr draw_title_art
    lda #<TITLE_STR
    sta ptr
    lda #>TITLE_STR
    sta ptr+1
    lda #9
    jsr print_center
    lda #<STORY_STR
    sta ptr
    lda #>STORY_STR
    sta ptr+1
    lda #12
    jsr print_center
    lda #<STR_1P
    sta ptr
    lda #>STR_1P
    sta ptr+1
    lda #19
    jsr print_center
    lda #<STR_2P
    sta ptr
    lda #>STR_2P
    sta ptr+1
    lda #21
    jsr print_center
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
    lda #112
@y_ok:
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
    jsr draw16
    lda state
    cmp #ST_TITLE
    bne @done
    ldy oam_i
    lda two_player
    beq @c1p
    lda #167
    jmp @cw
@c1p:
    lda #151
@cw:
    sta oam,y
    lda #SPR_CURSOR
    sta oam+1,y
    lda #2
    sta oam+2,y
    lda #84
    sta oam+3,y
    tya
    clc
    adc #4
    sta oam_i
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
    jmp @m_done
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
@m_done:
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
    sta keys
    sta interact_cnt
    sta kill_cnt
    sta npc_scored
    lda #START_LIVES
    sta lives
    jmp start_level
.endif

start_pressed:
    lda state
    cmp #ST_TITLE
    beq @new_game
    cmp #ST_END
    beq @title
    lda next_state
    cmp #2
    beq @continue
    cmp #1
    beq @go_lvl
@title:
    jmp goto_title
@new_game:
    lda #0
    sta level
    sta cur_player
    sta keys
    sta interact_cnt
    sta kill_cnt
    sta npc_scored
.ifdef RUNGUN_NATIVE
    sta shots_fired
    sta rg_shots_p2
    sta rg_weapon
    sta rg_weapon+1
.endif
.ifdef TACTICS_NATIVE
    sta tactics_turns
    sta tactics_charge
.endif
.ifdef JRPG_NATIVE
    sta battle_wins
    sta battle_turns
    lda #START_TONICS
    sta battle_tonics
.endif
    jsr clear_story_flags
    lda #START_LIVES
    sta lives
    lda #0
    sta score
    sta score+1
    sta score+2
    sta score+3
    jsr try_start_intro_cutscene
    bcc @go_lvl
    rts
@continue:
.ifdef JRPG_NATIVE
    lda #START_TONICS
    sta battle_tonics
.endif
    lda #START_LIVES
    sta lives
    lda #0
    sta score
    sta score+1
    sta score+2
    sta score+3
@go_lvl:
    jmp start_level

start_level:
.ifdef COLLECT_GOAL
.ifdef STAGE_COLLECT_GOALS
    ldx level
    lda LVL_COLLECT_GOAL,x
.else
    lda #COLLECT_GOAL
.endif
    sta items_left
.endif
    lda #0
    sta npc_scored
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
.ifdef VEHICLE
    lda #0
    sta in_car
    lda room
    sta car_room
    lda py
    sta car_y
    lda px_lo
    clc
    adc #16
    cmp #224
    bcc @car_x_ok
    lda px_lo
    sec
    sbc #16
@car_x_ok:
    sta car_x
.endif
    lda #0
    sta px_hi
    sta px_sub
    sta py_sub
    sta cam_lo
    sta cam_hi
    sta facing
    sta moving
    sta invuln
    sta hitstop
    sta atk_t
    sta drop_alive
    sta eb_alive
    sta eb_alive+1
    sta vfx_t
    sta vfx_t+1
    sta patch_n
    sta col_flag
    sta mus_idx
    sta jingle_mode
    sta sfx_p1_t
    sta sfx_p2_t
    sta sfx_noise_t
    sta p1_env
    sta p2_env
.ifdef STAGE_SONGS
    ldx level
    lda LVL_SONG,x
.else
    lda level
    and #1
.endif
    sta cur_song
    lda #1
    sta mus_t
    lda #3
    sta fade_level
    lda #1
    sta fade_dirty
    lda #4
    sta fade_t
    jsr load_entities
.ifdef RUNGUN_NATIVE
    lda #START_LIVES
    sta rg_p2hp
    jsr rungun_enter_room
.endif
    ; Switch to boss theme immediately if player spawns in boss room
    ldx boss_idx
    cpx #$FF
    beq @no_bs
    lda e_room,x
    cmp room
    bne @no_bs
    lda #2
    sta cur_song
@no_bs:
    jsr draw_room
    lda #ST_PLAY
    sta state
    jsr draw_sprites
    jmp ppu_on

load_entities:
    lda #$FF
    sta boss_idx
    lda #0
    ldx #MAX_ENT-1
@clr:
    sta e_alive,x
    sta e_flash,x
    sta e_cd,x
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
    sta tmp
    and #$E0
    sta e_type,x
    lda tmp
    and #$0F
    asl
    asl
    asl
    asl
    sta e_y,x
    iny
    lda #1
    sta e_alive,x
    sta e_dir,x
    lda e_type,x
    cmp #$20
    beq @hp_boss
    cmp #$40
    beq @hp_guard
.if .defined(JRPG_NATIVE) .or .defined(TACTICS_NATIVE) .or .defined(RUNGUN_NATIVE)
    lda #NATIVE_FOE_HP
.else
    lda #1
.endif
    jmp @set_hp
@hp_guard:
    lda #3
    jmp @set_hp
@hp_boss:
    stx boss_idx
.ifdef BOSS_HP
    lda #BOSS_INITIAL_TICKS
    sta e_cd,x
    lda #BOSS_HP
.else
    lda #45
    sta e_cd,x
    lda #6
.endif
@set_hp:
    sta e_hp,x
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
    cmp #9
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

.if ROOM_COLS > 0
; Returns A = room % ROOM_COLS
room_mod_col:
    lda room
@m:
    cmp #ROOM_COLS
    bcc @r
    sec
    sbc #ROOM_COLS
    jmp @m
@r:
    rts
.endif

enter_room:
.ifdef RUNGUN_NATIVE
    jsr rungun_enter_room
.endif
    ; Clear active fireballs when changing rooms and toggle boss music
    lda #0
    sta eb_alive
    sta eb_alive+1
.ifdef STAGE_SONGS
    ldx level
    lda LVL_SONG,x
.else
    lda level
    and #1
.endif
    sta cur_song
    ldx boss_idx
    cpx #$FF
    beq @no_boss
    lda e_alive,x
    beq @no_boss
    lda e_room,x
    cmp room
    bne @no_boss
    lda #2
    sta cur_song
@no_boss:
    jsr ppu_off
    jsr draw_room
    jmp ppu_on

; Input: tmp = x, tmp+1 = y
spawn_vfx:
    ldx #0
@f:
    lda vfx_t,x
    beq @got
    inx
    cpx #MAX_VFX
    bne @f
    ldx #0
@got:
    lda #12
    sta vfx_t,x
    lda tmp
    sta vfx_x,x
    lda tmp+1
    sta vfx_y,x
    rts

play_frame:
.ifdef TACTICS_NATIVE
    jsr tactics_prepare_turn
    bcs @tactics_active
    jmp draw_sprites
@tactics_active:
    jmp @done_y
.endif
    lda invuln
    beq @ninv
    dec invuln
@ninv:
    lda atk_t
    beq @natk
    dec atk_t
@natk:
    ldx #MAX_VFX-1
@vd:
    lda vfx_t,x
    beq @vn
    dec vfx_t,x
@vn:
    dex
    bpl @vd
    lda hitstop
    beq @no_hs
    dec hitstop
    jmp draw_sprites
@no_hs:
    lda #0
    sta moving
    ; Normalize 4/8-way movement using configured integer+subpixel speed constants
    lda #TD_SPD_INT
    sta spd_int
    lda #TD_SPD_SUB
    sta spd_sub
    lda pad
    and #(PAD_L | PAD_R)
    beq @spd_ok
    lda pad
    and #(PAD_U | PAD_D)
    beq @spd_ok
    lda #TD_DIAG_INT
    sta spd_int
    lda #TD_DIAG_SUB
    sta spd_sub
@spd_ok:
.ifdef VEHICLE
    lda in_car
    beq @car_spd_ok
    inc spd_int
@car_spd_ok:
.endif
    ; Save old coords for revert on solid hit.
    lda px_lo
    sta tmp+2
    lda py
    sta tmp+3
    ; Right / Left
    lda pad
    and #PAD_R
    bne @do_right
    jmp @left
@do_right:
    lda #0
    sta facing
    lda #1
    sta moving
    lda px_sub
    clc
    adc spd_sub
    sta px_sub
    lda px_lo
    adc spd_int
    sta px_lo
    cmp #240
    bcc @chk_x_j
.if ROOM_COLS > 0
    jsr room_mod_col
    clc
    adc #1
    cmp #ROOM_COLS
    bcs @clamp_r
.endif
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
    jsr enter_room
    jmp @done_x
@clamp_r:
    lda #239
    sta px_lo
@chk_x_j:
    jmp @chk_x
@left:
    lda pad
    and #PAD_L
    bne @do_left
    jmp @done_x
@do_left:
    lda #1
    sta facing
    sta moving
    lda px_sub
    sec
    sbc spd_sub
    sta px_sub
    lda px_lo
    sbc spd_int
    sta px_lo
    bcs @chk_x
.if ROOM_COLS > 0
    jsr room_mod_col
    beq @clamp_l
.else
    lda room
    beq @clamp_l
.endif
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
    jsr enter_room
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
    bne @do_down
    jmp @up
@do_down:
    lda #2
    sta facing
    lda #1
    sta moving
    lda py_sub
    clc
    adc spd_sub
    sta py_sub
    lda py
    adc spd_int
    sta py
    cmp #224
    bcc @chk_y_j
.if ROOM_COLS > 0
    lda room
    clc
    adc #ROOM_COLS
    cmp num_rooms
    bcs @clamp_d
    sta room
    lda #12
    sta py
    jsr blocked_at
    bcc @ok_d
    lda room
    sec
    sbc #ROOM_COLS
    sta room
    lda tmp+3
    sta py
    jmp @done_y
@ok_d:
    jsr enter_room
    jmp @done_y
.endif
@clamp_d:
    lda #223
    sta py
@chk_y_j:
    jmp @chk_y
@up:
    lda pad
    and #PAD_U
    bne @do_up
    jmp @done_y
@do_up:
    lda #3
    sta facing
    lda #1
    sta moving
    lda py_sub
    sec
    sbc spd_sub
    sta py_sub
    lda py
    sbc spd_int
    bcs @py_no_uf
    lda #0
@py_no_uf:
    sta py
.if ROOM_COLS > 0
    lda room
    cmp #ROOM_COLS
    bcc @up_clamp_chk
    lda py
    cmp #8
    bcs @chk_y
    lda room
    sec
    sbc #ROOM_COLS
    sta room
    lda #220
    sta py
    jsr blocked_at
    bcc @ok_u
    lda room
    clc
    adc #ROOM_COLS
    sta room
    lda tmp+3
    sta py
    jmp @done_y
@ok_u:
    jsr enter_room
    jmp @done_y
@up_clamp_chk:
.endif
    lda py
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
.ifdef JRPG_NATIVE
    jsr jrpg_reward_tonic
.endif
.ifdef COLLECT_GOAL
    lda items_left
    beq @collected
    dec items_left
@collected:
.endif
.ifdef HEAL_PICKUP
    lda lives
    cmp #HEAL_LIFE_CAP
    bcs @healthy
    inc lives
@healthy:
.endif
    lda #SFX_COLLECT
    jsr play_sfx
    jmp @drop_chk
@n4:
    cmp #7
    bne @n7
    jsr queue_clear_tile
    inc keys
    lda #SFX_COLLECT
    jsr play_sfx
    jmp @drop_chk
@n7:
    cmp #5
    bne @drop_chk
.ifdef JRPG_NATIVE
    jsr jrpg_foes_remain
    bcs @drop_chk
.elseif .defined(TACTICS_NATIVE)
    jsr tactics_foes_remain
    bcs @drop_chk
.elseif .defined(RUNGUN_NATIVE)
    jsr rungun_foes_remain
    bcs @drop_chk
.endif
.ifdef COLLECT_GOAL
    lda items_left
    bne @drop_chk
.endif
.ifdef DEFEAT_BOSS
    lda level
    cmp #(NUM_LEVELS - 1)
    beq @drop_chk
.endif
    jmp reach_exit
@drop_chk:
    lda drop_alive
    beq @interact
    lda drop_room
    cmp room
    bne @interact
    lda drop_x
    sec
    sbc px_lo
    clc
    adc #8
    cmp #23
    bcs @interact
    lda drop_y
    sec
    sbc py
    clc
    adc #8
    cmp #23
    bcs @interact
    lda #0
    sta drop_alive
    lda lives
    cmp #HEAL_LIFE_CAP
    bcs @drop_sfx
    inc lives
@drop_sfx:
    lda #SFX_COLLECT
    jsr play_sfx
@interact:
.ifdef VEHICLE
    lda pad_new
    and #PAD_B
    beq @no_veh_btn
    jsr toggle_vehicle
@no_veh_btn:
.endif
    lda pad_new
    and #PAD_A
    beq @ents
    jsr check_interact
    lda state
    cmp #ST_PLAY
    beq @ents
    cmp #ST_DIALOG
    beq @dlg_out
    rts
@ents:
.ifdef TACTICS_NATIVE
    jsr tactics_enemy_turn
.else
.ifdef RUNGUN_NATIVE
    jsr rungun_tick
.endif
    jsr update_entities
.ifndef JRPG_NATIVE
    jsr update_fireballs
.endif
.endif
@dlg_out:
    jmp draw_sprites

.ifdef VEHICLE
toggle_vehicle:
    lda in_car
    beq @try_enter
    lda #0
    sta in_car
    lda room
    sta car_room
    lda px_lo
    sta car_x
    lda py
    sta car_y
    lda #SFX_TALK
    jmp play_sfx
@try_enter:
    lda car_room
    cmp room
    bne @tv_done
    lda car_x
    sec
    sbc px_lo
    clc
    adc #24
    cmp #49
    bcs @tv_done
    lda car_y
    sec
    sbc py
    clc
    adc #24
    cmp #49
    bcs @tv_done
    lda #1
    sta in_car
    lda car_x
    sta px_lo
    lda car_y
    sta py
    lda #SFX_COLLECT
    jmp play_sfx
@tv_done:
    rts
.endif

check_interact:
    lda #0
    sta dlg_opened
    ; Probe 4 cardinal directions for NPC (8), Door (6), or Chest (9), guarding 8-bit wraparound.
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
    lda dlg_opened
    beq @p_left
    rts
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
    lda dlg_opened
    beq @p_down
    rts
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
    lda dlg_opened
    beq @p_up
    rts
@p_up:
    lda py
    sec
    sbc #4
    bcc @slash
    sta qy
    lda px_lo
    clc
    adc #8
    sta qx_lo
    jsr try_interact
    lda dlg_opened
    beq @slash
    rts
@slash:
.ifdef JRPG_NATIVE
    rts
.elseif .defined(TACTICS_NATIVE)
    jmp tactics_attack
.elseif .defined(RUNGUN_NATIVE)
    rts
.else
    ; Start visible directional sword slash
    lda #10
    sta atk_t
    lda facing
    sta atk_dir
    cmp #0
    bne @sf1
    lda px_lo
    clc
    adc #16
    sta atk_x
    lda py
    clc
    adc #4
    sta atk_y
    jmp @sf_sfx
@sf1:
    cmp #1
    bne @sf2
    lda px_lo
    sec
    sbc #8
    bcs @sf1x
    lda #0
@sf1x:
    sta atk_x
    lda py
    clc
    adc #4
    sta atk_y
    jmp @sf_sfx
@sf2:
    cmp #2
    bne @sf3
    lda px_lo
    clc
    adc #4
    sta atk_x
    lda py
    clc
    adc #16
    sta atk_y
    jmp @sf_sfx
@sf3:
    lda px_lo
    clc
    adc #4
    sta atk_x
    lda py
    sec
    sbc #8
    bcs @sf3y
    lda #0
@sf3y:
    sta atk_y
@sf_sfx:
    lda #SFX_ATTACK
    jsr play_sfx
    ; Damage enemies overlapping sword slash or immediate melee range
    ldx #0
@e:
    lda e_alive,x
    bne @e_on
    jmp @en
@e_on:
    lda e_room,x
    cmp room
    beq @e_rm
    jmp @en
@e_rm:
    lda e_xlo,x
    sec
    sbc atk_x
.ifdef WIDE_SLASH
    ; Compare absolute distance so a slash cannot wrap across a room edge.
    bcs :+
    eor #$FF
    adc #1                      ; carry clear after borrow
:
    cmp #27
.else
    clc
    adc #18
    cmp #37
.endif
    bcc @e_yok
    jmp @en
@e_yok:
    lda e_y,x
    sec
    sbc atk_y
.ifdef WIDE_SLASH
    ; Compare absolute distance so a slash cannot wrap across a room edge.
    bcs :+
    eor #$FF
    adc #1                      ; carry clear after borrow
:
    cmp #27
.else
    clc
    adc #18
    cmp #37
.endif
    bcc @e_hit
    jmp @en
@e_hit:
    stx ent_i
    lda #2
    sta hitstop
    dec e_hp,x
    bne @e_hurt
    lda #0
    sta e_alive,x
    lda e_xlo,x
    sta tmp
    lda e_y,x
    sta tmp+1
    jsr spawn_vfx
    inc kill_cnt
    ldx ent_i
    lda e_type,x
    cmp #$20
    bne @e_reg_dead
    ; Boss defeated: +500 score and clear stage
    ldx #0
@bsc:
    stx ent_i
    ldx #1
    jsr add_score
    ldx ent_i
    inx
    cpx #5
    bne @bsc
    jmp reach_exit
@e_reg_dead:
    lda kill_cnt
    and #1
    bne @e_sc
    lda drop_alive
    bne @e_sc
    lda #1
    sta drop_alive
    sta drop_room
    lda room
    sta drop_room
    lda e_xlo,x
    clc
    adc #4
    sta drop_x
    lda e_y,x
    clc
    adc #4
    sta drop_y
@e_sc:
    ldx #2
    jsr add_score
    ldx ent_i
    jmp @en
@e_hurt:
    lda #10
    sta e_flash,x
    ; Knockback away from player if not blocked (6 px)
    lda e_xlo,x
    cmp px_lo
    bcc @kb_l
    clc
    adc #6
    cmp #224
    bcs @kb_done
    sta e_xlo,x
    jmp @kb_done
@kb_l:
    sec
    sbc #6
    cmp #16
    bcc @kb_done
    sta e_xlo,x
@kb_done:
    ldx #2
    jsr add_score
    ldx ent_i
@en:
    inx
    cpx #MAX_ENT
    bcs @ci_done
    jmp @e
@ci_done:
    rts
.endif

try_interact:
    jsr class_at
    cmp #8
    beq @talk
    cmp #6
    beq @door
    cmp #9
    beq @chest
    rts
@talk:
    lda #1
    sta dlg_opened
    inc interact_cnt
    lda npc_scored
    bne @talk_no_sc
    lda #1
    sta npc_scored
    ldx #2
    jsr add_score
@talk_no_sc:
    lda #SFX_TALK
    jsr play_sfx
    jmp open_dialog
@door:
    lda keys
    beq @locked
    dec keys
    inc interact_cnt
    jsr queue_clear_tile
    lda #SFX_TALK
    jmp play_sfx
@chest:
    inc interact_cnt
    jsr queue_clear_tile
    lda q_col
    and #$0F
    asl
    asl
    asl
    asl
    sta tmp
    lda q_row
    asl
    asl
    asl
    asl
    sta tmp+1
    jsr spawn_vfx
    ldx #1
    jsr add_score
    ldx #1
    jsr add_score
    lda lives
    cmp #5
    bcs @ch_sfx
    inc lives
@ch_sfx:
    lda #SFX_COLLECT
    jmp play_sfx
@locked:
    rts

open_dialog:
    ; Pick last matching dialogue in NPC_TEXT_LO/HI for current room and story_flags
    lda #$FF
    sta tmp+2
    ldx #0
@dlook:
    lda NPC_TEXT_ROOM,x
    cmp #$FF
    beq @rm_ok
    cmp room
    bne @dnext
@rm_ok:
    lda NPC_TEXT_FREQ,x
    jsr check_story_flag
    beq @dnext
    stx tmp+2
@dnext:
    inx
    cpx #NPC_TEXT_COUNT
    bne @dlook
    ldx tmp+2
    cpx #$FF
    bne @matched
    lda #<NPC_STR
    sta dlg_ptr
    lda #>NPC_STR
    sta dlg_ptr+1
    jmp render_dialog_page
@matched:
    lda NPC_TEXT_FSET,x
    jsr set_story_flag
    lda NPC_TEXT_LO,x
    sta dlg_ptr
    lda NPC_TEXT_HI,x
    sta dlg_ptr+1
render_dialog_page:
    jsr ppu_off
    ; Preserve metatile row 10 attributes (low nibble of $23E8..$23EF); set rows 22..27 to palette 3
    lda PPUSTATUS
    lda #$23
    sta PPUADDR
    lda #$E8
    sta PPUADDR
    lda PPUDATA                 ; dummy buffered read
    ldx #0
@dr:
    lda PPUDATA
    and #$0F
    ora #$F0
    sta col_l,x
    inx
    cpx #8
    bne @dr
    lda PPUSTATUS
    lda #$23
    sta PPUADDR
    lda #$E8
    sta PPUADDR
    ldx #0
@da1:
    lda col_l,x
    sta PPUDATA
    inx
    cpx #8
    bne @da1
    ldx #8
    lda #$FF
@da2:
    sta PPUDATA
    dex
    bne @da2
    ; Clear rows 22..27 ($22C0..$237F, 192 bytes)
    lda #$22
    sta PPUADDR
    lda #$C0
    sta PPUADDR
    ldx #192
    lda #0
@dc:
    sta PPUDATA
    dex
    bne @dc
    ; Top border row 22 ($22C1..$22DE)
    lda #$22
    sta PPUADDR
    lda #$C1
    sta PPUADDR
    ldx #30
    lda #$2D
@dt:
    sta PPUDATA
    dex
    bne @dt
    ; Bottom border row 27 ($2361..$237E)
    lda #$23
    sta PPUADDR
    lda #$61
    sta PPUADDR
    ldx #30
    lda #$2D
@db:
    sta PPUDATA
    dex
    bne @db
    ; Wrapped 26x3 text on rows 23..25
    lda #23
    sta tmp+2
    jsr draw_wrapped_page
    lda dlg_more
    beq @d_end
    lda #<STR_STORY_MORE
    sta ptr
    lda #>STR_STORY_MORE
    sta ptr+1
    jmp @d_pr
@d_end:
    lda #<STR_PRESS
    sta ptr
    lda #>STR_PRESS
    sta ptr+1
@d_pr:
    lda #26
    jsr print_center
    lda #ST_DIALOG
    sta state
    jsr draw_sprites
    jmp ppu_on

spawn_boss_fireball:
    ; X = boss slot
    stx ent_i
    ldy #0
@ff:
    lda eb_alive,y
    beq @fgot
    iny
    cpy #MAX_EB
    bne @ff
    rts
@fgot:
    lda #1
    sta eb_alive,y
    lda e_xlo,x
    clc
    adc #4
    sta eb_x,y
    lda e_y,x
    clc
    adc #4
    sta eb_y,y
    ; Aim vx toward player (-1, +1)
    lda px_lo
    cmp e_xlo,x
    bcc @vxl
    lda #1
    jmp @vxs
@vxl:
    lda #$FF
@vxs:
    sta eb_vx,y
    ; Aim vy toward player (-1, 0, +1)
    lda py
    sec
    sbc e_y,x
    bcc @vyu
    cmp #12
    bcc @vy0
    lda #1
    jmp @vys
@vyu:
    cmp #$F4
    bcs @vy0
    lda #$FF
    jmp @vys
@vy0:
    lda #0
@vys:
    sta eb_vy,y
    ldx ent_i
    rts

update_fireballs:
    ldx #0
@fl:
    lda eb_alive,x
    beq @fn
    lda eb_x,x
    clc
    adc eb_vx,x
    cmp #8
    bcc @fkill
    cmp #244
    bcs @fkill
    sta eb_x,x
    lda eb_y,x
    clc
    adc eb_vy,x
    cmp #20
    bcc @fkill
    cmp #228
    bcs @fkill
    sta eb_y,x
    lda invuln
    bne @fn
    lda eb_x,x
    sec
    sbc px_lo
    clc
    adc #6
    cmp #21
    bcs @fn
    lda eb_y,x
    sec
    sbc py
    clc
    adc #6
    cmp #21
    bcs @fn
    lda #0
    sta eb_alive,x
    jmp hurt_player
@fkill:
    lda #0
    sta eb_alive,x
@fn:
    inx
    cpx #MAX_EB
    bne @fl
    rts

update_entities:
    ldx #MAX_ENT-1
@fd:
    lda e_flash,x
    beq @fnf
    dec e_flash,x
@fnf:
    dex
    bpl @fd
    lda frame
    and #1
    bne @go
    rts
@go:
    ldx #0
@l:
    stx ent_i
    lda e_alive,x
    bne @e_on
    jmp @next
@e_on:
    lda e_room,x
    cmp room
    beq @e_rm
    jmp @next
@e_rm:
    lda e_type,x
    cmp #$80
    beq @wisp
    cmp #$20
    beq @boss
    jmp @patrol
@wisp:
.ifdef SOLID_CHASERS
    jsr chase_solid
    jmp @hit
.else
    ; Chaser wisp: floats directly toward player X/Y
    lda e_xlo,x
    cmp px_lo
    beq @wy
    bcc @wx_r
    dec e_xlo,x
    lda #1
    sta e_dir,x
    jmp @wy
@wx_r:
    inc e_xlo,x
    lda #0
    sta e_dir,x
@wy:
    lda e_y,x
    cmp py
    beq @hit_j
    bcc @wy_d
    dec e_y,x
    jmp @hit_j
@wy_d:
    inc e_y,x
.endif
@hit_j:
    jmp @hit
@boss:
.ifndef JRPG_NATIVE
    ; Dungeon Guardian Boss: fires aimed orb every 50 frames and chases slowly
    dec e_cd,x
    bne @bmove
.ifdef BOSS_HP
    ldy e_hp,x
    lda BOSS_TICKS-1,y
.else
    lda #50
.endif
    sta e_cd,x
    jsr spawn_boss_fireball
.endif
@bmove:
    lda frame
    and #2
    beq @hit_j
.ifdef SOLID_CHASERS
    jsr chase_solid
    jmp @hit
.else
    lda e_xlo,x
    cmp px_lo
    beq @by
    bcc @bx_r
    cmp #17
    bcc @by
    dec e_xlo,x
    lda #1
    sta e_dir,x
    jmp @by
@bx_r:
    cmp #224
    bcs @by
    inc e_xlo,x
    lda #0
    sta e_dir,x
@by:
    lda e_y,x
    cmp py
    beq @hit_j
    bcc @by_d
    cmp #33
    bcc @hit_j
    dec e_y,x
    jmp @hit_j
@by_d:
    cmp #200
    bcs @hit_j
    inc e_y,x
    jmp @hit_j
.endif
@patrol:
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
.ifdef VEHICLE
    lda in_car
    beq @hurt_p
    lda e_type,x
    cmp #$20
    beq @hurt_p
    jsr vehicle_ram_enemy
    ldx ent_i
    jmp @next
@hurt_p:
.endif
.ifdef JRPG_NATIVE
    jmp jrpg_begin_battle
.else
    jmp hurt_player
.endif
@next:
    inx
    cpx #MAX_ENT
    bcs @r
    jmp @l
@r:
    rts

.ifdef SOLID_CHASERS
; Bounded axis-separated pursuit. Test the leading two hitbox corners
; against the same wall/door/chest classes as the player. Slide on the
; free axis if the other is blocked. No pathfinding queue or extra RAM.
chase_solid:
    lda e_xlo,x
    cmp px_lo
    beq @axis_y
    bcc @right
    cmp #1
    bcc @axis_y
    lda #1
    sta e_dir,x
    lda e_xlo,x
    clc
    adc #2                  ; next x + 3
    jmp @probe_x
@right:
    cmp #239
    bcs @axis_y
    lda #0
    sta e_dir,x
    lda e_xlo,x
    clc
    adc #13                 ; next x + 12
@probe_x:
    sta qx_lo
    lda e_y,x
    clc
    adc #3
    sta qy
    jsr class_at
    jsr is_solid
    ldx ent_i
    bcs @axis_y
    lda e_y,x
    clc
    adc #13
    sta qy
    jsr class_at
    jsr is_solid
    ldx ent_i
    bcs @axis_y
    lda e_dir,x
    beq @move_right
    dec e_xlo,x
    jmp @axis_y
@move_right:
    inc e_xlo,x
@axis_y:
    lda e_y,x
    cmp py
    beq @done
    bcc @down
    cmp #1
    bcc @done
    clc
    adc #2                 ; next y + 3
    jmp @probe_y
@down:
    cmp #223
    bcs @done
    clc
    adc #14                ; next y + 13
@probe_y:
    sta qy
    lda e_xlo,x
    clc
    adc #3
    sta qx_lo
    jsr class_at
    jsr is_solid
    ldx ent_i
    bcs @done
    lda e_xlo,x
    clc
    adc #12
    sta qx_lo
    jsr class_at
    jsr is_solid
    ldx ent_i
    bcs @done
    lda e_y,x
    cmp py
    bcc @move_down
    dec e_y,x
    rts
@move_down:
    inc e_y,x
@done:
    rts
.endif

.ifdef VEHICLE
vehicle_ram_enemy:
    stx ent_i
    lda #20
    sta invuln
    lda #SFX_ATTACK
    jsr play_sfx
    ldx ent_i
    dec e_hp,x
    bne @ram_hurt
    lda #0
    sta e_alive,x
    lda e_xlo,x
    sta tmp
    lda e_y,x
    sta tmp+1
    jsr spawn_vfx
    inc kill_cnt
    ldx #2
    jsr add_score
    rts
@ram_hurt:
    lda #10
    sta e_flash,x
    lda e_xlo,x
    cmp px_lo
    bcc @rkb_l
    clc
    adc #6
    cmp #224
    bcs @rkb_sc
    sta e_xlo,x
    jmp @rkb_sc
@rkb_l:
    sec
    sbc #6
    cmp #16
    bcc @rkb_sc
    sta e_xlo,x
@rkb_sc:
    ldx #2
    jmp add_score
.endif

hurt_player:
    dec lives
    beq @die
    lda #60
    sta invuln
    lda #SFX_DIE
    jmp play_sfx
@die:
.ifndef RUNGUN_NATIVE
    lda two_player
    beq @d_st
    lda cur_player
    eor #1
    sta cur_player
@d_st:
.endif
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
    lda #2
    sta next_state
    jmp show_message
@d:
    jmp draw_sprites

; X = digit index (0 thousands .. 3 ones)
add_score:
    lda score
    sta prev_thous
    jsr @inc_dig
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
@inc_dig:
    inc score,x
    lda score,x
    cmp #10
    bcc @ir
    lda #0
    sta score,x
    dex
    bpl @inc_dig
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
    ; Heart + lives at y=11 (6 sprites total on scanline 11)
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
    ; Key icon + count at y=21
    lda #21
    sta oam+8,y
    sta oam+12,y
    lda #SPR_KEY
    sta oam+9,y
    lda keys
    clc
    adc #$30
    sta oam+13,y
    lda #2
    sta oam+10,y
    sta oam+14,y
    lda #16
    sta oam+11,y
    lda #26
    sta oam+15,y
    ; Stage 1-N at y=21 (5 sprites total on scanline 21)
    lda #21
    sta oam+16,y
    sta oam+20,y
    sta oam+24,y
    lda #$31
    sta oam+17,y
    lda #$2D
    sta oam+21,y
    lda level
    clc
    adc #$31
    sta oam+25,y
    lda #2
    sta oam+18,y
    sta oam+22,y
    sta oam+26,y
    lda #116
    sta oam+19,y
    lda #124
    sta oam+23,y
    lda #132
    sta oam+27,y
    tya
    clc
    adc #28
    sta oam_i
    ; Boss HP pips at y=29 when in boss room
    ldx boss_idx
    cpx #$FF
    beq @hud_done
    lda e_alive,x
    beq @hud_done
    lda e_room,x
    cmp room
    bne @hud_done
    lda e_hp,x
    beq @hud_done
    sta tmp
    ldy oam_i
    ldx #0
@bp:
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
    adc #104
    sta oam+3,y
    iny
    iny
    iny
    iny
    inx
    cpx tmp
    bcc @bp
    sty oam_i
@hud_done:
.ifdef COLLECT_GOAL
    jmp draw_quota
.else
    rts
.endif

draw_sprites:
.ifdef JRPG_NATIVE
    lda state
    cmp #ST_BATTLE
    bne @jrpg_normal_sprites
    jmp jrpg_draw_battle
@jrpg_normal_sprites:
.endif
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
    bne @slash
    jmp @player
@chk_inv:
    lda invuln
    beq @player
    lda frame
    and #2
    bne @slash
@player:
    lda px_lo
    sta tmp
    lda py
    sta tmp+1
.ifdef VEHICLE
    lda in_car
    beq @foot_spr
    ldy #SPR_VEHICLE
    jmp @sel
@foot_spr:
.endif
    ldy #SPR_PLAYER
    lda moving
    beq @sel
    lda frame
.ifdef PLAYER_TICKS
    and #PLAYER_TICKS
.else
    and #8
.endif
    beq @sel
    ldy #SPR_PLAYER_B
@sel:
    sty tmp+2
    lda #0
    ldx facing
    cpx #1
    bne @nf
    lda #$40
@nf:
    sta tmp+3
    jsr draw16
@slash:
.ifdef RUNGUN_NATIVE
    jsr rungun_draw_coop
.endif
    lda atk_t
    beq @drop
    ldy oam_i
    lda atk_y
    sec
    sbc #1
    sta oam,y
    lda atk_dir
    cmp #2
    bcs @sl_v
    lda #SPR_SLASH_H
    sta oam+1,y
    lda #2
    ldx atk_dir
    cpx #1
    bne @sl_a
    ora #$40
    bne @sl_a
@sl_v:
    lda #SPR_SLASH_V
    sta oam+1,y
    lda #2
    ldx atk_dir
    cpx #2
    bne @sl_a
    ora #$80
@sl_a:
    sta oam+2,y
    lda atk_x
    sta oam+3,y
    tya
    clc
    adc #4
    sta oam_i
@drop:
.ifdef VEHICLE
    lda in_car
    bne @real_drop
    lda car_room
    cmp room
    bne @real_drop
    lda car_x
    sta tmp
    lda car_y
    sta tmp+1
    lda #SPR_VEHICLE
    sta tmp+2
    lda #0
    sta tmp+3
    jsr draw16
@real_drop:
.endif
    lda drop_alive
    beq @fireballs
    lda drop_room
    cmp room
    bne @fireballs
    ldy oam_i
    lda drop_y
    sec
    sbc #1
    sta oam,y
    lda #SPR_HEART_DROP
    sta oam+1,y
    lda #2
    sta oam+2,y
    lda drop_x
    sta oam+3,y
    tya
    clc
    adc #4
    sta oam_i
@fireballs:
    ldx #0
@fbl:
    lda eb_alive,x
    beq @fbn
    ldy oam_i
    lda eb_y,x
    sec
    sbc #1
    sta oam,y
    lda #SPR_ORB
    sta oam+1,y
    lda #2
    sta oam+2,y
    lda eb_x,x
    sta oam+3,y
    tya
    clc
    adc #4
    sta oam_i
@fbn:
    inx
    cpx #MAX_EB
    bne @fbl
@vfx:
    ldx #0
@vl:
    lda vfx_t,x
    beq @vn
    stx ent_i
    lda vfx_x,x
    sta tmp
    lda vfx_y,x
    sta tmp+1
    lda vfx_t,x
    cmp #7
    bcc @vb1
    lda #SPR_BOOM0
    jmp @vgo
@vb1:
    lda #SPR_BOOM1
@vgo:
    sta tmp+2
    lda #2
    sta tmp+3
    jsr draw16
    ldx ent_i
@vn:
    inx
    cpx #MAX_VFX
    bne @vl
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
    bne @e_on
    jmp @en
@e_on:
    lda e_room,x
    cmp room
    beq @e_here
    jmp @en
@e_here:
    lda oam_i
    cmp #240
    bcc @e_cap
    jmp @en
@e_cap:
    lda e_flash,x
    beq @e_draw
    lda frame
    and #2
    beq @e_draw
    jmp @en
@e_draw:
    lda e_xlo,x
    sta tmp
    lda e_y,x
    sta tmp+1
    lda e_type,x
    cmp #$20
    bne @e_reg
    ldy #SPR_BOSS
    lda frame
.ifdef ENEMY_TICKS
    and #ENEMY_TICKS
.else
    and #16
.endif
    beq @ef
    ldy #SPR_BOSS_B
    jmp @ef
@e_reg:
    ldy #SPR_ENEMY
    lda frame
.ifdef ENEMY_TICKS
    and #ENEMY_TICKS
.else
    and #16
.endif
    beq @ef
    ldy #SPR_ENEMY_B
@ef:
    sty tmp+2
    lda e_type,x
    cmp #$20
    beq @p3
    cmp #$80
    beq @p3
    cmp #$40
    beq @p2
    lda #1
    jmp @p_dir
@p2:
    lda #2
    jmp @p_dir
@p3:
    lda #3
@p_dir:
    sta tmp+3
    lda e_dir,x
    bne @eattr
    lda tmp+3
    ora #$40
    sta tmp+3
@eattr:
    jsr draw16
@en:
    ldx ent_i
    inx
    cpx #MAX_ENT
    bne @nw
    ldx #0
@nw:
    dec ent_cnt
    beq @done
    jmp @el
@done:
.ifdef RUNGUN_NATIVE
    jmp rungun_prune_oam
.else
    rts
.endif

.ifdef JRPG_NATIVE
.include "jrpg_runtime.inc"
.endif
.ifdef TACTICS_NATIVE
.include "tactics_runtime.inc"
.endif
.ifdef RUNGUN_NATIVE
.include "rungun_runtime.inc"
.endif
.include "mechanics.inc"
.include "story_runtime.inc"
.include "mmc3_runtime.inc"

.segment "RODATA"
STR_PRESS:    .byte "PRESS START", 0
STR_CLEAR:    .byte "LEVEL CLEAR!", 0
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

