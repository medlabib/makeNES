; Shared storytelling runtime (64-bit story_flags, 26x3 wrapped multi-page text,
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
    lda CUTSCENE_FSET,x
    jsr set_story_flag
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

; Called on new game (level == 0). Starts cutscene with after_level == 0 if defined.
; Output: C=1 if intro cutscene started, C=0 otherwise.
try_start_intro_cutscene:
    lda #CUTSCENE_COUNT
    beq @none
    ldx #0
@scan:
    lda CUTSCENE_LVL,x
    beq @found
    inx
    cpx #CUTSCENE_COUNT
    bne @scan
@none:
    clc
    rts
@found:
    stx cut_idx
    lda CUTSCENE_FSET,x
    jsr set_story_flag
    lda #1
    sta next_state
    lda CUTSCENE_SONG,x
    cmp #$FF
    beq @keep
    sta cur_song
    lda #0
    sta mus_idx
@keep:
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
ATTR_CLR_MASK:
    .byte $FC, $F3, $CF, $3F
ATTR_BG2_MASK:
    .byte $02, $08, $20, $80
STR_STORY_MORE:
    .byte "PRESS A FOR MORE", 0

; Draw centered title-screen emblem/banner (TITLE_ART_*) onto NT0 with BG2 attributes.
draw_title_art:
    lda #<TITLE_ART_MAP
    sta ptr
    lda #>TITLE_ART_MAP
    sta ptr+1
    lda #TITLE_ART_COL
    sta tmp
    lda #TITLE_ART_ROW
    sta tmp+1
    lda #TITLE_ART_W
    sta tmp+2
    lda #TITLE_ART_H
    sta tmp+3
    jmp draw_screen_art

; Draw centered ending-screen emblem/banner (END_ART_*) onto NT0 with BG2 attributes.
draw_ending_art:
    lda #<END_ART_MAP
    sta ptr
    lda #>END_ART_MAP
    sta ptr+1
    lda #END_ART_COL
    sta tmp
    lda #END_ART_ROW
    sta tmp+1
    lda #END_ART_W
    sta tmp+2
    lda #END_ART_H
    sta tmp+3
; Inputs: ptr = map, tmp=col, tmp+1=row, tmp+2=w, tmp+3=h (call with PPU rendering off).
draw_screen_art:
    lda tmp+2
    beq @early_done
    lda tmp+3
    bne @start
@early_done:
    rts
@start:
    lda tmp
    pha
    lda tmp+1
    pha
    lda tmp+2
    pha
    lda tmp+3
    pha
@row:
    lda tmp+1
    lsr
    lsr
    lsr
    ora #$20
    sta dlg_ptr+1
    lda tmp+1
    asl
    asl
    asl
    asl
    asl
    ora tmp
    sta dlg_ptr
    lda PPUSTATUS
    lda dlg_ptr+1
    sta PPUADDR
    lda dlg_ptr
    sta PPUADDR
    ldy #0
@col:
    lda (ptr),y
    sta PPUDATA
    iny
    cpy tmp+2
    bne @col
    jsr @adv_ptr
    inc tmp+1
    dec tmp+3
    bne @row
    ; Attribute pass (read-modify-write BG2 bits per 2x2 block)
    pla
    sta tmp+3                   ; h
    pla
    sta tmp+2                   ; w
    pla
    sta tmp+1                   ; start row
    pla
    sta tmp                     ; start col
    sta dlg_ptr                 ; save start col
    lda tmp+2
    clc
    adc tmp
    sta tmp+2                   ; end_col
    lda tmp+3
    clc
    adc tmp+1
    sta tmp+3                   ; end_row
    lda dlg_ptr
    and #$FE
    sta dlg_ptr                 ; align start col down to 2x2 boundary
    lda tmp+1
    and #$FE
    sta tmp+1                   ; align start row down to 2x2 boundary
@arow:
    lda dlg_ptr
    sta tmp                     ; cur_col = aligned start col
@acol:
    ; attr_lo = $C0 + ((cur_row >> 2) << 3) + (cur_col >> 2)
    lda tmp+1
    lsr
    lsr
    asl
    asl
    asl
    sta dlg_ptr+1
    lda tmp
    lsr
    lsr
    clc
    adc dlg_ptr+1
    adc #$C0
    sta dlg_ptr+1
    ; Quadrant Y = ((cur_row & 2) ? 2 : 0) | ((cur_col & 2) ? 1 : 0)
    lda tmp+1
    and #$02
    sta ptr
    lda tmp
    and #$02
    lsr
    ora ptr
    tay
    lda PPUSTATUS
    lda #$23
    sta PPUADDR
    lda dlg_ptr+1
    sta PPUADDR
    lda PPUDATA                 ; dummy read primes buffer
    lda PPUDATA                 ; real attribute byte
    and ATTR_CLR_MASK,y
    ora ATTR_BG2_MASK,y
    pha
    lda PPUSTATUS
    lda #$23
    sta PPUADDR
    lda dlg_ptr+1
    sta PPUADDR
    pla
    sta PPUDATA
    lda tmp
    clc
    adc #2
    sta tmp
    cmp tmp+2
    bcc @acol
    lda tmp+1
    clc
    adc #2
    sta tmp+1
    cmp tmp+3
    bcc @arow
@done:
    rts
@adv_ptr:
    lda tmp+2
    clc
    adc ptr
    sta ptr
    bcc @ap_ok
    inc ptr+1
@ap_ok:
    rts

