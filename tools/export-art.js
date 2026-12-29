// Saves today's painted art and numbers for the Rust game.
// Usage: node tools/export-art.js ../threejs-gulp
const fs = require('fs'), path = require('path');
const { chromium } = require('playwright');
const old = path.resolve(process.argv[2] || '../threejs-gulp');
const root = path.join(__dirname, '..');

(async () => {
  const { serve } = require(path.join(old, 'tools/server'));
  const srv = await serve(old), browser = await chromium.launch(), page = await browser.newPage();
  const expose = (file, names) => page.route(`**/js/${file}`, async route => {
    const res = await route.fetch();
    route.fulfill({ response: res, body: `${await res.text()}\nexport { ${names} };\n` });
  });
  await expose('art.js', 'spriteFor, turnSprite, spikes, shapeOf');
  await expose('scenery.js', 'rockSprite, capSprite');
  await page.goto(`${srv.url}/index.html`);
  await page.waitForFunction(() => !!window.game);
  const { files, data } = await page.evaluate(async () => {
    const art = await import('./js/art.js'), { rockSprite, capSprite } = await import('./js/scenery.js');
    const reef = ZONES[0].fish.filter(f => f.behavior !== 'jelly'), shark = { key: 'class-shark', ...CLASSES[0].spec };
    const files = {};
    for (const spec of [shark, ...reef]) {
      files[`fish/${spec.key}.png`] = art.spriteFor(spec, null).c.toDataURL();
      for (let step = 1; step <= art.TURNS; step++) files[`fish/${spec.key}.turn${step}.webp`] = art.turnSprite(spec, null, step).c.toDataURL('image/webp', 0.9);
    }
    // Spikes to go round puffers and spiny fish: white, so the game can tint them.
    for (const shape of new Set(reef.map(f => f.shape))) {
      const px = 160, c = document.createElement('canvas');
      c.width = c.height = 1.7 * px;
      const g = c.getContext('2d');
      g.setTransform(px, 0, 0, px, c.width / 2, c.height / 2);
      art.spikes(g, art.shapeOf({ key: 'plain', shape }), 0.13, 0xffffff);
      files[`spikes/${shape}.png`] = c.toDataURL();
    }
    for (let i = 0; i < 4; i++) {
      const layers = rockSprite(0x647f86, i), c = document.createElement('canvas');
      c.width = layers.face.c.width;
      c.height = layers.face.c.height;
      for (const l of ['back', 'fill', 'face']) c.getContext('2d').drawImage(layers[l].c, 0, 0);
      files[`rocks/rock${i}.png`] = c.toDataURL();
    }
    [0xff6f91, 0xff8771, 0xff9f91].forEach((color, i) => { files[`rocks/coral${i}.png`] = capSprite(color).c.toDataURL(); });
    const data = {
      fish: reef.map(f => ({ key: f.key, name: f.name, rank: f.rank, shape: f.shape, behavior: f.behavior, speed: f.speed, weight: f.weight, fin: f.fin, group: f.group ?? null, puffBy: f.puffBy ?? 0 })),
      stage: STAGE, player: PLAYER, boost: BOOST, tuning: TUNING, shapeR: SHAPE_R, worldX: WORLD.x,
      reach: CLASSES[0].mods.reach, comboGap: COMBO_GAP, comboMax: COMBO_MAX, variantChance: VARIANT_CHANCE, variants: VARIANTS,
    };
    return { files, data };
  });
  for (const [name, url] of Object.entries(files)) {
    const to = path.join(root, 'assets', name);
    fs.mkdirSync(path.dirname(to), { recursive: true });
    fs.writeFileSync(to, Buffer.from(url.split(',')[1], 'base64'));
  }
  fs.writeFileSync(path.join(root, 'data/reef.json'), JSON.stringify(data, null, 1) + '\n');
  console.log(Object.keys(files).length, 'images and data/reef.json saved');
  await browser.close();
  srv.close();
})();
