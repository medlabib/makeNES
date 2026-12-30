// Smoke test the exact WASM and JavaScript pair shipped by Pages against every cartridge.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
const site=resolve(process.argv[2] || '_site');
const glue=await readFile(resolve(site,'nes-emulator.js'),'utf8');
const {default:init,NesEmulator}=await import('data:text/javascript;base64,'+Buffer.from(glue).toString('base64'));
const wasm=await init({module_or_path:await readFile(resolve(site,'nes-emulator_bg.wasm'))});
const manifest=JSON.parse(await readFile(resolve(site,'roms/manifest.json'),'utf8'));
assert.equal(manifest.verification,'build_only');
assert.ok(manifest.games.length>0);
const seen=new Set();
for(const game of manifest.games) {
  assert.match(game.file,/^[\w.-]+\.nes$/i);
  assert.ok(!seen.has(game.file),'Duplicate cartridge');
  seen.add(game.file);
  const rom=await readFile(resolve(site,'roms',game.file));
  assert.equal(rom.length,game.bytes);
  assert.equal(createHash('sha256').update(rom).digest('hex'),game.sha256);
  const emu=new NesEmulator(44100);
  try {
    emu.load_rom(game.file,rom);
    let samples=0, peak=0, colors=0;
    const frames=new Set();
    for(let frame=0;frame<150;frame++){
      emu.set_button(0,3,frame>=25&&frame<35);
      emu.set_button(1,3,frame>=25&&frame<35);
      emu.set_button(0,7,frame>=45&&frame<140);
      emu.set_button(1,6,frame>=45&&frame<140);
      emu.set_button(0,0,frame>=50&&frame%20<6);
      emu.set_button(1,1,frame>=50&&frame%20<6);
      emu.step_frame();
      const audio=emu.drain_audio();
      for(const sample of audio){assert.ok(Number.isFinite(sample));peak=Math.max(peak,Math.abs(sample));}
      samples+=audio.length;
      if(frame%30===29){
        assert.equal(emu.frame_len(),256*240*4);
        const rgba=new Uint8Array(wasm.memory.buffer,emu.frame_ptr(),emu.frame_len());
        const unique=new Set();
        for(let i=0;i<rgba.length;i+=4) unique.add((rgba[i]<<16)|(rgba[i+1]<<8)|rgba[i+2]);
        colors=Math.max(colors,unique.size);
        frames.add(createHash('sha256').update(rgba).digest('hex'));
      }
    }
    assert.ok(colors>=2,`${game.file}: blank/corrupt video`);
    assert.ok(frames.size>=2,`${game.file}: no frame changes`);
    assert.ok(samples>0 && peak>0.0001,`${game.file}: no audible samples`);
    emu.clear_buttons();emu.reset(true);emu.step_frame();
    console.log(`PASS ${game.file}: ${colors} colors, ${frames.size} distinct frames, ${samples} audio samples`);
  } finally {emu.free();}
}
