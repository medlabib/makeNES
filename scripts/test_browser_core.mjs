// Smoke test the exact WASM and JavaScript pair shipped by Pages against every cartridge.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { deflateSync } from 'node:zlib';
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

 // Follow the authored controller timelines for the four expansion examples.
 // This is a browser-core regression, not a substitute for the Mesen RAM and timing checks.
const expansion = new Map([['moonwell',90],['iron_causeway',75],['signal_patrol',55],['brass_ward',150]]);
const buttons = ['a','b','select','start','up','down','left','right'];
function png(rgba) {
  const chunk=(name,data)=>{
    const payload=Buffer.concat([Buffer.from(name),data]);
    let crc=0xffffffff;
    for(const byte of payload) {
      crc^=byte;
      for(let b=0;b<8;b++) crc=(crc>>>1)^((crc&1)?0xedb88320:0);
    }
    const len=Buffer.alloc(4), tail=Buffer.alloc(4);
    len.writeUInt32BE(data.length);tail.writeUInt32BE((crc^0xffffffff)>>>0);
    return Buffer.concat([len,payload,tail]);
  };
  const header=Buffer.alloc(13);header.writeUInt32BE(256,0);header.writeUInt32BE(240,4);header[8]=8;header[9]=6;
  const rows=Buffer.alloc(240*(1+256*4));
  for(let y=0;y<240;y++) Buffer.from(rgba.subarray(y*1024,(y+1)*1024)).copy(rows,y*1025+1);
  return Buffer.concat([Buffer.from([137,80,78,71,13,10,26,10]),chunk('IHDR',header),chunk('IDAT',deflateSync(rows)),chunk('IEND',Buffer.alloc(0))]);
}
await mkdir(resolve(site,'showcase'),{recursive:true});
for(const [name,capture] of expansion) {
  const game=manifest.games.find(g=>g.file===name+'.nes');
  assert.ok(game,'Missing expansion cartridge '+name);
  assert.equal(game.source,'examples/'+name);
  const replay=JSON.parse(await readFile(new URL('../examples/'+name+'/campaign.json',import.meta.url),'utf8'));
  const rom=await readFile(resolve(site,'roms',game.file));
  function play(withP2, limit) {
    const emu=new NesEmulator(44100);
    try {
      emu.load_rom(game.file,rom);
      const signatures=new Set();let screenshot, peak=0;
      for(let frame=1;frame<=limit;frame++){
        for(const [port,segments] of [[0,replay.inputs],[1,withP2?(replay.inputs_p2||[]):[]]]) {
          const pressed=new Set(segments.filter(s=>s.from<=frame&&frame<=s.to).flatMap(s=>s.buttons));
          for(const [index,button] of buttons.entries()) emu.set_button(port,index,pressed.has(button));
        }
        emu.step_frame();
        for(const sample of emu.drain_audio()){assert.ok(Number.isFinite(sample));peak=Math.max(peak,Math.abs(sample));}
        if(frame%10===0||frame===capture){
          const rgba=new Uint8Array(wasm.memory.buffer,emu.frame_ptr(),emu.frame_len());
          assert.equal(rgba.length,256*240*4);
          signatures.add(createHash('sha256').update(rgba).digest('hex'));
          if(frame===capture) screenshot=Buffer.from(rgba);
        }
      }
      return {signatures,screenshot,peak};
    } finally {emu.free();}
  }
  const result=play(true,replay.frames);
  assert.ok(result.signatures.size>=3 && result.peak>0.0001,name+': replay has no audiovisual progression');
  assert.ok(result.screenshot);
  if(name==='signal_patrol'){
    const solo=play(false,capture);
    assert.notDeepEqual(result.screenshot,solo.screenshot,'Controller 2 did not independently affect native rendered play');
  }
  await writeFile(resolve(site,'showcase',name+'.png'),png(result.screenshot));
  console.log('PASS authored browser replay '+name+' ('+result.signatures.size+' distinct frames)');
}
