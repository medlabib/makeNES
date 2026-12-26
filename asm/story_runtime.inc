; Shared Stage A storytelling runtime (64-bit story_flags, 26x3 wrapped multi-page text,
; between-stage ST_CUTSCENE letterbox screen, and conditional multi-ending selector).

clear_story_flags:
    lda #0
    ldx #7
@csf:
    sta story_flags,x
    dex
    bpl @csf
    rts

; Input: A = flag index 0..63 ($FF = always true). Output: Z=0 if set/true, Z=1 if clear.
; Preserves X.
check_story_flag:
    cmp #$FF
    beq @yes
    stx tmp+3
    pha
    and #$07
    tay
    pla
    lsr
    lsr
    lsr
    tax
    lda story_flags,x
    and STORY_BIT_MASK,y
    ldx tmp+3
    rts
@yes:
    lda #1
    rts

; Input: A = flag index 0..63 ($FF = no-op). Preserves X.
set_story_flag:
    cmp #$FF
    beq @done
    stx tmp+3
    pha
    and #$07
    tay
    pla
    lsr
    lsr
    lsr
    tax
    lda story_flags,x
    ora STORY_BIT_MASK,y
    sta story_flags,x
    ldx tmp+3
@done:
    rts

; Input: dlg_ptr = wrapped text pointer, tmp+2 = starting nametable row (col 3, width 26)
; Output: dlg_more = 1 if paused at $FD (dlg_ptr advanced past $FD), 0 if reached $00.
draw_wrapped_page:
    lda #0
    sta dlg_more
@line:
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
    ora #$03
    sta tmp
    lda PPUSTATUS
    lda tmp+1
    sta PPUADDR
    lda tmp
    sta PPUADDR
    ldy #0
@ch:
    lda (dlg_ptr),y
    beq @hit_end
    cmp #$FE
    beq @hit_nl
    cmp #$FD
    beq @hit_pg
    sta PPUDATA
    iny
    bne @ch
@hit_nl:
    iny
    jsr advance_dlg_ptr
    inc tmp+2
    jmp @line
@hit_pg:
    iny
    jsr advance_dlg_ptr
    lda #1
    sta dlg_more
    rts
@hit_end:
    rts

advance_dlg_ptr:
    tya
    clc
    adc dlg_ptr
    sta dlg_ptr
    bcc @ok
    inc dlg_ptr+1
@ok:
    rts

; Called from reach_exit right after `inc level`.
; Output: C=1 if a cutscene was started (caller should return), C=0 if none matched.
try_start_cutscene:
    lda #CUTSCENE_COUNT
    beq @none
    ldx #0
@scan:
    lda CUTSCENE_LVL,x
    cmp level
    beq @found
    inx
    cpx #CUTSCENE_COUNT
    bne @scan
@none:
    clc
    rts
@found:
    stx cut_idx
    lda level
    cmp #NUM_LEVELS
    bcs @to_end
    lda #1
    jmp @set_ns
@to_end:
    lda #3
@set_ns:
    sta next_state
    lda CUTSCENE_SONG,x
    cmp #$FF
    beq @keep_song
    sta cur_song
    lda #0
    sta mus_idx
@keep_song:
    lda CUTSCENE_TXT_LO,x
    sta dlg_ptr
    lda CUTSCENE_TXT_HI,x
    sta dlg_ptr+1
    jsr render_cutscene_page
    sec
    rts

render_cutscene_page:
    jsr ppu_off
    lda #$FF
    jsr clear_nt
    ; Letterbox horizontal dividers on rows 4 and 23
    lda PPUSTATUS
    lda #$20
    sta PPUADDR
    lda #$80
    sta PPUADDR
    ldx #32
    lda #$2D
@top_bar:
    sta PPUDATA
    dex
    bne @top_bar
    lda #$22
    sta PPUADDR
    lda #$E0
    sta PPUADDR
    ldx #32
    lda #$2D
@bot_bar:
    sta PPUDATA
    dex
    bne @bot_bar
    ; Optional speaker heading on row 8
    ldx cut_idx
    lda CUTSCENE_SPK_LO,x
    sta ptr
    lda CUTSCENE_SPK_HI,x
    sta ptr+1
    ldy #0
    lda (ptr),y
    beq @no_spk
    lda #8
    jsr print_center
@no_spk:
    ; Wrapped 26x3 text on rows 12..14
    lda #12
    sta tmp+2
    jsr draw_wrapped_page
    lda dlg_more
    beq @prompt_start
    lda #<STR_STORY_MORE
    sta ptr
    lda #>STR_STORY_MORE
    sta ptr+1
    jmp @draw_prompt
@prompt_start:
    lda #<STR_PRESS
    sta ptr
    lda #>STR_PRESS
    sta ptr+1
@draw_prompt:
    lda #20
    jsr print_center
    lda #ST_CUTSCENE
    sta state
    jmp screen_common

cutscene_tick:
    lda pad_new
    and #(PAD_A | PAD_B | PAD_START)
    beq @wait
    lda dlg_more
    beq @finish
    jmp render_cutscene_page
@finish:
    lda next_state
    cmp #3
    beq @go_end
    jmp start_level
@go_end:
    jmp show_ending
@wait:
    rts

; Select ending text pointer into `ptr` (checks ENDING_COUNT rules, falls back to END_STR).
select_ending_ptr:
    lda #<END_STR
    sta ptr
    lda #>END_STR
    sta ptr+1
    lda #ENDING_COUNT
    beq @done
    ldx #0
@loop:
    lda score
    cmp ENDING_MIN_THOUS,x
    bcc @next
    lda ENDING_FREQ,x
    jsr check_story_flag
    beq @next
    lda ENDING_LO,x
    sta ptr
    lda ENDING_HI,x
    sta ptr+1
    rts
@next:
    inx
    cpx #ENDING_COUNT
    bne @loop
@done:
    rts

STORY_BIT_MASK:
    .byte $01, $02, $04, $08, $10, $20, $40, $80
STR_STORY_MORE:
    .byte "PRESS A FOR MORE", 0
