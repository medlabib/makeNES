; MMC3 (Mapper 4 / TxROM) hardware runtime:
; - Bank switching ($8000/$8001) for 8 KB PRG banks and 1 KB / 2 KB CHR-ROM banks
; - Scanline IRQ counter ($C000/$C001/$E000/$E001)
; - Battery-backed PRG-RAM ($6000-$7FFF) checksummed save/load
; - APU DMC ($4010-$4013) 1-bit DPCM sample playback

MMC3_BANK_SEL  = $8000
MMC3_BANK_DATA = $8001
MMC3_MIRROR    = $A000
MMC3_PRG_RAM   = $A001
MMC3_IRQ_LATCH = $C000
MMC3_IRQ_RELOAD= $C001
MMC3_IRQ_DIS   = $E000
MMC3_IRQ_EN    = $E001

SRAM_BASE      = $6000

.ifdef MAPPER_4
; Initialize MMC3 mirroring, PRG-RAM enable, IRQ disable, default PRG and CHR banks.
mmc3_init:
    lda #(MIRRORING ^ 1)        ; MMC3: 0=vertical, 1=horizontal
    sta MMC3_MIRROR
    lda #$80                    ; enable PRG-RAM ($6000-$7FFF), writable
    sta MMC3_PRG_RAM
    sta MMC3_IRQ_DIS            ; disable scanline IRQ
    ; Default 2 KB BG banks (R0=0, R1=2) and 1 KB SPR banks (R2=4, R3=5, R4=6, R5=7)
    ldx #0
    lda #0
    jsr mmc3_set_reg
    ldx #1
    lda #2
    jsr mmc3_set_reg
    ldx #2
    lda #4
    jsr mmc3_set_reg
    ldx #3
    lda #5
    jsr mmc3_set_reg
    ldx #4
    lda #6
    jsr mmc3_set_reg
    ldx #5
    lda #7
    jsr mmc3_set_reg
    ; Default PRG banks (R6=0 at $8000, R7=1 at $A000)
    ldx #6
    lda #0
    jsr mmc3_set_reg
    ldx #7
    lda #1
    jmp mmc3_set_reg

; Write value A to MMC3 bank register X (0..7)
mmc3_set_reg:
    stx MMC3_BANK_SEL
    sta MMC3_BANK_DATA
    rts

; Switch 8 KB PRG bank at $8000-$9FFF (R6) to A
mmc3_switch_prg:
    ldx #6
    jmp mmc3_set_reg

; Switch 2 KB BG CHR bank 0 ($0000-$07FF, R0) to even 1 KB bank A
mmc3_chr_bg0:
    ldx #0
    jmp mmc3_set_reg

; Switch 2 KB BG CHR bank 1 ($0800-$0FFF, R1) to even 1 KB bank A
mmc3_chr_bg1:
    ldx #1
    jmp mmc3_set_reg

; Switch 1 KB SPR CHR bank at $1800-$1BFF (R4, tiles $80..$BF) to 1 KB bank A
mmc3_chr_spr_lo:
    ldx #4
    jmp mmc3_set_reg

; Switch 1 KB SPR CHR bank at $1C00-$1FFF (R5, tiles $C0..$FF) to 1 KB bank A
mmc3_chr_spr_hi:
    ldx #5
    jmp mmc3_set_reg

; Arm MMC3 scanline IRQ to fire after A scanlines
mmc3_arm_irq:
    sta MMC3_IRQ_DIS
    sta MMC3_IRQ_LATCH
    sta MMC3_IRQ_RELOAD
    sta MMC3_IRQ_EN
    rts

; Disable and acknowledge MMC3 scanline IRQ
mmc3_dis_irq:
    sta MMC3_IRQ_DIS
    rts

; Save hiscore[4], level, and story_flags[8] to battery PRG-RAM ($6000-$600F) with checksum.
sram_save:
    lda #$4D                    ; 'M'
    sta SRAM_BASE+0
    lda #$4E                    ; 'N'
    sta SRAM_BASE+1
    ldx #0
@sh:
    lda hiscore,x
    sta SRAM_BASE+2,x
    inx
    cpx #4
    bne @sh
    lda level
    sta SRAM_BASE+6
    ldx #0
@sf:
    lda story_flags,x
    sta SRAM_BASE+7,x
    inx
    cpx #8
    bne @sf
    jsr sram_checksum
    sta SRAM_BASE+15
    rts

; Validate magic and checksum without changing gameplay state.
sram_valid:
    lda SRAM_BASE+0
    cmp #$4D
    bne @bad
    lda SRAM_BASE+1
    cmp #$4E
    bne @bad
    jsr sram_checksum
    cmp SRAM_BASE+15
    bne @bad
    sec
    rts
@bad:
    clc
    rts

; Only an unfinished campaign has a resumable stage.
sram_has_checkpoint:
    lda SRAM_BASE+6
    cmp #NUM_LEVELS
    bcs @bad
    jmp sram_valid
@bad:
    clc
    rts

; Load from battery PRG-RAM if magic + checksum match. C=1 loaded, C=0 invalid.
sram_load:
    jsr sram_valid
    bcc @bad
    ldx #0
@lh:
    lda SRAM_BASE+2,x
    sta hiscore,x
    inx
    cpx #4
    bne @lh
    lda SRAM_BASE+6
    cmp #NUM_LEVELS
    bcs @skip_lvl
    sta level
@skip_lvl:
    ldx #0
@lf:
    lda SRAM_BASE+7,x
    sta story_flags,x
    inx
    cpx #8
    bne @lf
    sec
    rts
@bad:
    clc
    rts

; Title-only B press: load a valid checkpoint, reset transient score.
; START remains a new game; never load a completed or corrupt campaign.
sram_continue_pressed:
    lda pad_new
    and #PAD_B
    beq @no
    jsr sram_has_checkpoint
    bcc @no
    jsr sram_load
    lda #0
    sta score
    sta score+1
    sta score+2
    sta score+3
    sec
    rts
@no:
    clc
    rts

; Called with rendering off while drawing the title.
sram_draw_continue:
    jsr sram_has_checkpoint
    bcc @no
    lda #<STR_SRAM_CONTINUE
    sta ptr
    lda #>STR_SRAM_CONTINUE
    sta ptr+1
    lda #24
    jmp print_center
@no:
    rts
STR_SRAM_CONTINUE:
    .byte "B CONTINUE", 0

sram_checksum:
    lda #$5A
    ldx #0
@ck:
    eor SRAM_BASE,x
    clc
    adc #$13
    inx
    cpx #15
    bne @ck
    rts

; Trigger 1-bit DPCM sample A (0=hit/thud, 1=whistle/horn, 2=explosion/crowd) on APU DMC ($4010-$4013).
play_dmc:
    tax
    lda #$0F                    ; stop any active DMC playback
    sta $4015
    lda DMC_RATE,x
    sta $4010
    lda #$40                    ; center 7-bit DAC level
    sta $4011
    lda DMC_ADDR,x              ; $C000 + addr*64
    sta $4012
    lda #$03                    ; 3*16 + 1 = 49 bytes (~0.015s..0.04s)
    sta $4013
    lda #$1F                    ; enable DMC + all 4 tonal channels
    sta $4015
    rts

DMC_RATE:
    .byte $0E, $0F, $0B         ; fast punchy hit, high whistle, deep boom
DMC_ADDR:
    .byte $F0, $F1, $F2         ; $FC00, $FC40, $FC80

.segment "DMC"
; 3 compact 64-byte 1-bit DPCM waveforms aligned at $FC00, $FC40, $FC80
DMC_SAMPLE_0:
    .byte $AA,$55,$FF,$00,$FF,$00,$F0,$0F,$CC,$33,$AA,$55,$AA,$55,$CC,$33
    .byte $AA,$55,$AA,$55,$99,$66,$AA,$55,$AA,$55,$AA,$55,$AA,$55,$AA,$55
    .byte $AA,$55,$AA,$55,$AA,$55,$AA,$55,$AA,$55,$AA,$55,$AA,$55,$AA,$55
    .byte $AA,$55,$AA,$55,$AA,$55,$AA,$55,$AA,$55,$AA,$55,$AA,$55,$AA,$55
DMC_SAMPLE_1:
    .byte $F0,$F0,$0F,$0F,$F0,$F0,$0F,$0F,$F0,$F0,$0F,$0F,$F0,$F0,$0F,$0F
    .byte $CC,$CC,$33,$33,$CC,$CC,$33,$33,$CC,$CC,$33,$33,$CC,$CC,$33,$33
    .byte $AA,$AA,$55,$55,$AA,$AA,$55,$55,$AA,$AA,$55,$55,$AA,$AA,$55,$55
    .byte $AA,$55,$AA,$55,$AA,$55,$AA,$55,$AA,$55,$AA,$55,$AA,$55,$AA,$55
DMC_SAMPLE_2:
    .byte $FF,$FF,$00,$00,$FE,$01,$FC,$03,$F8,$07,$F0,$0F,$E0,$1F,$C0,$3F
    .byte $E6,$19,$D5,$2A,$CC,$33,$B4,$4B,$AA,$55,$96,$69,$AA,$55,$99,$66
    .byte $AA,$55,$A5,$5A,$AA,$55,$AA,$55,$AA,$55,$AA,$55,$AA,$55,$AA,$55
    .byte $AA,$55,$AA,$55,$AA,$55,$AA,$55,$AA,$55,$AA,$55,$AA,$55,$AA,$55
.segment "CODE"
.endif
