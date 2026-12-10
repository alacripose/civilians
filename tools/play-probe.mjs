// Measure how this page maps input to motion, so the play driver steers from numbers and not from
// an assumption: what a key press moves, and what a mouse pixel turns. Kept as the instrument the
// play driver's convention came from.
import { chromium } from 'playwright';

const URL = process.env.CIV_URL || 'http://127.0.0.1:4173';
const browser = await chromium.launch({ channel: 'msedge', headless: true, args: ['--enable-gpu'] });
const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
await page.goto(URL + '/', { waitUntil: 'load' });
await page.waitForFunction(() => typeof window.__civPlay === 'function');
await page.evaluate(() => document.querySelector('#lock')?.classList.add('hidden'));
await page.mouse.click(640, 360);
await new Promise((r) => setTimeout(r, 500));
const st = () => page.evaluate(() => window.__civPlay());
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

let a = await st();
console.log(`start (${a.x.toFixed(2)}, ${a.z.toFixed(2)}) yaw ${a.yaw.toFixed(3)} locked ${a.locked}`);
await page.keyboard.down('KeyW');
await sleep(1200);
await page.keyboard.up('KeyW');
await sleep(200);
let b = await st();
const dx = b.x - a.x;
const dz = b.z - a.z;
console.log(`walk 1.2 s: dx ${dx.toFixed(2)} dz ${dz.toFixed(2)}  bearing atan2(dx,-dz) ${Math.atan2(dx, -dz).toFixed(3)}  yaw ${b.yaw.toFixed(3)}`);

// Turn with the mouse, then the same walk again.
const before = (await st()).yaw;
let x = 640;
for (let i = 0; i < 10; i++) {
  x += 30;
  await page.mouse.move(x, 360);
  await sleep(25);
}
const after = (await st()).yaw;
console.log(`mouse +300 px: yaw ${before.toFixed(3)} -> ${after.toFixed(3)} (${(after - before).toFixed(3)} rad, ${((after - before) / 300).toFixed(5)} rad/px)`);
a = await st();
await page.keyboard.down('KeyW');
await sleep(1200);
await page.keyboard.up('KeyW');
await sleep(200);
b = await st();
console.log(`walk after turn: dx ${(b.x - a.x).toFixed(2)} dz ${(b.z - a.z).toFixed(2)} bearing ${Math.atan2(b.x - a.x, -(b.z - a.z)).toFixed(3)} yaw ${b.yaw.toFixed(3)}`);
console.log(`near at the end: ${b.near}`);
await browser.close();
