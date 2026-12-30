// Exercise the deployed WASM player in Chromium rather than a mock core.
import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { resolve, sep, extname } from 'node:path';
import { chromium } from 'playwright';
const root = resolve(process.argv[2] || '_site');
const manifest = JSON.parse(await readFile(resolve(root,'roms/manifest.json'),'utf8'));
const rom = manifest.games.find(g => g.genre === 'platformer');
assert.ok(rom, 'Missing platformer showcase');
const files = {'.html':'text/html','.js':'text/javascript','.wasm':'application/wasm','.json':'application/json','.nes':'application/octet-stream'};
const server = createServer(async (req,res) => {
  try {
    const path = resolve(root, decodeURIComponent(new URL(req.url,'http://localhost').pathname).replace(/^\/+/, '') || 'index.html');
    if (!path.startsWith(root+sep)) throw new Error('outside site');
    res.writeHead(200,{'Content-Type':files[extname(path)] || 'application/octet-stream'});
    res.end(await readFile(path));
  } catch { if (!res.headersSent) res.writeHead(404); res.end(); }
});
await new Promise(done => server.listen(0,'127.0.0.1',done));
const origin = 'http://127.0.0.1:'+server.address().port;
let browser;
async function bounds(page, label) {
  const result = await page.evaluate(() => {
    const deck = document.querySelector('.play-deck');
    const screen = document.querySelector('.screen-wrap').getBoundingClientRect();
    const bad = [];
    const fit = r => r.left >= -1 && r.right <= innerWidth + 1 && r.top >= -1 && r.bottom <= innerHeight+1;
    const overlap = (a,b) => a.left < b.right-1 && a.right > b.left+1 && a.top < b.bottom-1 && a.bottom > b.top+1;
    if (document.documentElement.scrollWidth > innerWidth+1) bad.push('horizontal overflow');
    for (const el of deck.querySelectorAll('.screen-wrap,.sys-row,.controller:not([hidden])')) {
      const r = el.getBoundingClientRect();
      if (!fit(r)) bad.push(el.className + ': ' + JSON.stringify(r.toJSON()));
      if (el.matches('.controller') && overlap(r,screen)) bad.push('screen overlaps controller');
      if (el.matches('.controller')) for (const b of el.querySelectorAll('[data-btn]')) {
        const c = b.getBoundingClientRect();
        if (c.left < r.left-1 || c.right > r.right+1 || c.top < r.top-1 || c.bottom > r.bottom+1) bad.push('outside controller: '+b.dataset.btn);
      }
    }
    return {bad,screen:[screen.width,screen.height],viewport:[innerWidth,innerHeight]};
  });
  assert.deepEqual(result.bad, [], label+': '+JSON.stringify(result));
  assert.ok(result.screen[0] >= 100);
}
try {
  browser = await chromium.launch({headless:true,args:['--no-sandbox'],...(process.env.CHROMIUM_PATH ? {executablePath:process.env.CHROMIUM_PATH}:{})});
  const page = await browser.newPage({viewport:{width:320,height:720},isMobile:true,hasTouch:true});
  const errors = [];
  page.on('pageerror', err => errors.push(err.message));
  await page.addInitScript(() => {
    window.testPads = [];
    window.testCalls = [];
    window.testSteps = 0;
    Object.defineProperty(navigator,'getGamepads',{value:()=>window.testPads});
  });
  await page.route('**/nes-emulator.js', async route => {
    const response = await route.fetch();
    await route.fulfill({response, body: (await response.text()) + `
const realStep = NesEmulator.prototype.step_frame;
NesEmulator.prototype.step_frame = function() { window.testSteps++; return realStep.call(this); };
const realButton = NesEmulator.prototype.set_button;
NesEmulator.prototype.set_button = function(p,b,on) { window.testCalls.push([p,b,on]); return realButton.call(this,p,b,on); };`});
  });
  await page.goto(origin+'/?rom='+encodeURIComponent('roms/'+rom.file));
  await page.waitForFunction(() => document.querySelector('#status').textContent.startsWith('Ready:'),undefined,{timeout:30000});
  assert.equal(await page.locator('.cart-btn').count(),manifest.games.length);
  assert.ok(!(await page.locator('#showcase-panel').isVisible()));
  await bounds(page,'320×720 solo');
  await page.locator('#shelf-toggle').tap();
  assert.ok(await page.locator('#showcase-panel').isVisible());
  await page.locator('#shelf-toggle').tap();
  await page.locator('#play-btn').tap();
  await page.waitForFunction(() => document.querySelector('#status').textContent.startsWith('Playing:'));
  await page.waitForFunction(() => window.testSteps > 5);
  await page.keyboard.down('KeyX');
  await page.keyboard.down('Numpad3');
  await page.waitForFunction(() => [0,1].every(p => window.testCalls.some(([port,b,on])=>port===p && b===0 && on)));
  await page.keyboard.up('KeyX');
  await page.keyboard.up('Numpad3');
  await page.locator('#p2-toggle').tap();
  await bounds(page,'320×720 dual');
  const touch = page.locator('#controller-p2 [data-btn="b"]');
  await touch.tap();
  await page.waitForFunction(() => window.testCalls.some(([p,b,on])=>p===1 && b===1 && on));
  await page.setViewportSize({width:360,height:640});
  await bounds(page,'360×640 dual');
  await page.setViewportSize({width:667,height:375});
  await bounds(page,'667×375 dual landscape');
  await page.setViewportSize({width:320,height:720});
  await page.evaluate(() => {
    const pad = index => ({index,connected:true,buttons:Array.from({length:16},(_,i)=>({pressed:i===1})),axes:[0,0]});
    window.testCalls = [];
    window.testPads = [pad(0),pad(1)];
  });
  await page.waitForFunction(() => [0,1].every(p => window.testCalls.some(([port,b,on])=>port===p && b===0 && on)));
  await page.evaluate(() => {window.testCalls=[];window.testPads=[null,window.testPads[1]];});
  await page.waitForFunction(() => window.testCalls.some(([p,b,on])=>p===0 && b===0 && !on));
  assert.equal(await page.locator('#gamepad-status').textContent(),'Gamepads: P2 connected');
  await page.evaluate(() => {window.testCalls=[];window.testPads=[];});
  await page.waitForFunction(() => window.testCalls.some(([p,b,on])=>p===1 && b===0 && !on));
  await page.locator('#pause').tap();
  const stopped = await page.evaluate(()=>window.testSteps);
  await page.waitForTimeout(200);
  assert.equal(await page.evaluate(()=>window.testSteps),stopped);
  await page.locator('#reset').tap();
  await page.waitForFunction(n=>window.testSteps>n,stopped);
  await page.locator('#file').setInputFiles({name:'bad.nes',mimeType:'application/octet-stream',buffer:Buffer.alloc(0)});
  assert.match(await page.locator('#status').innerText(),/too small/);
  await page.locator('#play-btn').tap();
  await page.waitForFunction(() => document.querySelector('#status').textContent.startsWith('Playing:'));
  const download = page.waitForEvent('download');
  await page.locator('#download-rom').tap();
  assert.equal((await download).suggestedFilename(),rom.file);
  await page.route('**/roms/'+rom.file+'?*',route=>route.fulfill({body:Buffer.from('tampered')}));
  await page.goto(origin+'/?rom='+encodeURIComponent('roms/'+rom.file+'?stale=1'));
  await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('checksum mismatch'));
  assert.ok(!(await page.locator('#play-btn').isVisible()));
  await page.goto(origin+'/?rom='+encodeURIComponent('%bad'));
  await page.waitForFunction(()=>document.querySelector('#status').textContent.includes('Invalid ROM URL'));
  // Confirm the browser drives actual native game state, not just wrapper calls.
  const football = manifest.games.find(g => g.genre === 'football');
  assert.ok(football, 'Missing native football showcase');
  await page.goto(origin+'/?rom='+encodeURIComponent('roms/'+football.file));
  await page.waitForFunction(() => document.querySelector('#status').textContent.startsWith('Ready:'));
  await page.locator('#play-btn').tap();
  await page.waitForFunction(() => document.querySelector('#status').textContent.startsWith('Playing:'));
  // The native title selector is an 8x8 cursor at x=72; y=105 for 1P,
  // y=121 for 2P. The light cursor pixels contrast against the blue title.
  const cursorAt = y => {
    const pixels = document.querySelector('#nes_canvas').getContext('2d').getImageData(72,y,8,8).data;
    let light = 0;
    for (let i=0; i<pixels.length; i+=4) if (pixels[i]>170 && pixels[i+1]>150) light++;
    return light >= 5;
  };
  await page.waitForFunction(cursorAt,105);
  await page.keyboard.down('Space');
  await page.waitForFunction(cursorAt,121);
  await page.keyboard.up('Space');
  const title = await page.evaluate(() => [...document.querySelector('#nes_canvas').getContext('2d').getImageData(8,40,240,56).data]);
  await page.keyboard.down('Enter');
  await page.waitForFunction(before => {
    const now = document.querySelector('#nes_canvas').getContext('2d').getImageData(8,40,240,56).data;
    let changed=0;
    for(let i=0;i<now.length;i+=4) if(now[i]!==before[i] || now[i+1]!==before[i+1] || now[i+2]!==before[i+2]) changed++;
    return changed>2000;
  },title);
  await page.keyboard.up('Enter');
  const desktop = await browser.newPage({viewport:{width:1440,height:900}});
  desktop.on('pageerror',err=>errors.push(err.message));
  await desktop.goto(origin);
  await desktop.waitForFunction(()=>document.querySelector('#status').textContent.startsWith('WASM ready'));
  await desktop.locator('.cart-btn').first().waitFor();
  await bounds(desktop,'1440×900 solo');
  assert.ok(await desktop.locator('#showcase-panel').isVisible());
  await desktop.locator('#p2-toggle').click();
  await bounds(desktop,'1440×900 dual');
  await desktop.setViewportSize({width:1024,height:600});
  await bounds(desktop,'1024×600 dual');
  assert.deepEqual(errors,[]);
  console.log('PASS Chromium: live WASM frames, compact controllers, both input ports, gamepad disconnect, library, pause/reset, download, hosted hash, invalid file/URL and native 2P football selection/start');
} finally { await browser?.close(); server.close(); }
