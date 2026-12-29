// Saves today's painted art as PNG files for the Rust game.
// Usage: node tools/export-art.js ../threejs-gulp
const fs = require('fs'), path = require('path');
const { chromium } = require('playwright');
const old = path.resolve(process.argv[2] || '../threejs-gulp');
const out = path.join(__dirname, '..', 'assets');
const FISH = ['class-shark'];

(async () => {
  const { serve } = require(path.join(old, 'tools/server'));
  const srv = await serve(old), browser = await chromium.launch(), page = await browser.newPage();
  const expose = (file, names) => page.route(`**/js/${file}`, async route => {
    const res = await route.fetch();
    route.fulfill({ response: res, body: `${await res.text()}\nexport { ${names} };\n` });
  });
  await expose('art.js', 'spriteFor, turnSprite');
  await expose('scenery.js', 'rockSprite');
  await page.goto(`${srv.url}/index.html`);
  await page.waitForFunction(() => !!window.game);
  const files = await page.evaluate(async keys => {
    const art = await import('./js/art.js'), { rockSprite } = await import('./js/scenery.js');
    const specs = [...ZONES.flatMap(z => z.fish), ...CLASSES.map(c => ({ key: `class-${c.key}`, ...c.spec }))];
    const files = {};
    for (const key of keys) {
      const spec = specs.find(s => s.key === key);
      files[`fish/${key}.png`] = art.spriteFor(spec, null).c.toDataURL();
      for (let step = 1; step <= art.TURNS; step++) files[`fish/${key}.turn${step}.png`] = art.turnSprite(spec, null, step).c.toDataURL();
    }
    for (let i = 0; i < 4; i++) {
      const layers = rockSprite(0x647f86, i), c = document.createElement('canvas');
      c.width = layers.face.c.width;
      c.height = layers.face.c.height;
      for (const l of ['back', 'fill', 'face']) c.getContext('2d').drawImage(layers[l].c, 0, 0);
      files[`rocks/rock${i}.png`] = c.toDataURL();
    }
    return files;
  }, FISH);
  for (const [name, url] of Object.entries(files)) fs.writeFileSync(path.join(out, name), Buffer.from(url.split(',')[1], 'base64'));
  console.log(Object.keys(files).length, 'images saved to', out);
  await browser.close();
  srv.close();
})();
