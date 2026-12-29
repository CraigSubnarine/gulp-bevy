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
  await expose('art.js', 'spriteFor, turnSprite, spikes, shapeOf, badgeImage');
  await expose('scenery.js', 'rockSprite, capSprite, sprite, haze, branchCoral, brainCoral, tubeCoral, fanCoral, weed, anemone, boulder, spire, cloud, headland, LAYERS');
  await page.route('**/js/game.js', async route => {
    const res = await route.fetch();
    route.fulfill({ response: res, body: `${await res.text()}\nwindow.__scene = scene;\n` });
  });
  await page.goto(`${srv.url}/index.html`);
  await page.waitForFunction(() => !!window.game);
  const { files, data } = await page.evaluate(async () => {
    const art = await import('./js/art.js'), { rockSprite, capSprite } = await import('./js/scenery.js');
    const reef = ZONES[0].fish.filter(f => f.behavior !== 'jelly');
    const starters = CLASSES.map(c => ({ key: `class-${c.key}`, ...c.spec }));
    const files = {};
    for (const spec of [...starters, ...reef, EXTRAS.grow.fish]) {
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
    // Everything below is drawn by today's own code onto a canvas: (x0, y0)-(x1, y1) in the drawing's units, y up.
    const sizes = {};
    const snap = (name, [x0, y0, x1, y1], px, draw, type = 'image/png') => {
      const c = document.createElement('canvas');
      c.width = Math.ceil((x1 - x0) * px);
      c.height = Math.ceil((y1 - y0) * px);
      const g = c.getContext('2d');
      g.setTransform(px, 0, 0, -px, -x0 * px, y1 * px);
      g.lineJoin = g.lineCap = 'round';
      draw(g);
      files[name] = c.toDataURL(type, 0.9);
      sizes[name.replace(/\.\w+$/, '')] = [x1 - x0, y1 - y0, (x0 + x1) / 2, (y0 + y1) / 2];
    };
    const scenery = await import('./js/scenery.js');
    const { makeOyster, makePickup, makeShard, makeWreck, makeLair, makeFish } = await (async () => ({ ...art, makeWreck: scenery.makeWreck, makeLair: scenery.makeLair }))();
    for (const [name, open, pearl, black] of [['closed', 0, false, false], ['empty', 1, false, false], ['white', 1, true, false], ['black', 1, true, true]]) {
      const o = makeOyster();
      o.hinge.rotation.x = -0.95 * open;
      o.pearl.visible = pearl;
      o.setBlack(black);
      snap(`things/oyster-${name}.png`, [-0.65, -0.15, 0.65, 1.05], 300, g => o.root.paint(g));
    }
    for (const kind of Object.keys(PICKUPS.kinds)) snap(`things/pickup-${kind}.png`, [-64, -64, 64, 64], 1.5, g => makePickup(kind).paint(g));
    const shard = makeShard();
    shard.glint.visible = false;
    snap('things/shard.png', [-96, -96, 96, 96], 1.2, g => shard.root.paint(g));
    // The wreck and the Moray's rock stand on the sea floor: draw them with the floor at 0.
    WORLD.y = STAGE.depth;
    let seed = 7;
    const rand = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
    const wreck = makeWreck(rand), lair = makeLair(rand), floor = -WORLD.y - 20;
    snap('things/wreck.webp', [-1300, -40, 1150, 760], 0.6, g => { g.translate(0, -floor); wreck.mesh.paint(g); }, 'image/webp');
    snap('things/lair.webp', [-760, -200, 760, 900], 0.7, g => { g.translate(0, -floor); lair.mesh.paint(g); }, 'image/webp');
    const spec = ZONES[0].apex.spec;
    for (const [name, jaw] of [['moray', 0], ['moray-open', -0.45]]) {
      const m = makeFish({ key: 'apex-moray', ...spec });
      if (m.yaw) m.yaw.rotation.y = 0;
      m.jaw.rotation.z = jaw;
      snap(`things/${name}.png`, [-0.62, -0.31, 0.62, 0.31], 900, g => m.root.paint(g));
    }
    // Mines, falling rocks, insects and the gull, drawn by the extras themselves.
    const game = window.game, list = game.extras.list;
    game.G.stage = true;
    game.G.t = 0.1;
    const node = order => window.__scene.children.find(n => n.order === order && n.draw);
    const only = (order, items, item, name, box, px) => { items.length = 0; items.push(item); snap(name, box, px, g => node(order).paint(g)); items.length = 0; };
    const allView = { x0: -1e6, x1: 1e6, y0: -1e6, y1: 1e6 };
    game.camera.position.set(0, 0);
    only(25, list.mines, { x: 0, y: 0, y0: 0, phase: 0, live: true }, 'things/mine.png', [-100, -320, 100, 100], 1.2);
    only(50, list.rocks, { x: 0, y: 0, r: 70, warn: 0, spin: 0 }, 'things/falling.png', [-90, -90, 90, 90], 1.4);
    game.G.t = 0;
    only(50, list.rocks, { x: 0, y: 0, r: 70, warn: 1, spin: 0 }, 'things/warning.png', [-70, -60, 70, 60], 1.4);
    only(52, list.bugs, { x: 0, y: 0, v: 1, phase: 0 }, 'things/bug.png', [-75, -55, 45, 60], 1.6);
    for (const [name, mode, t] of [['gull-up', 'warn', 0.2], ['gull-down', 'warn', 0.6], ['gull-dive', 'dive', 0.2]]) {
      game.G.t = t + 1;
      game.extras.bird = { x: 0, y: 0, vx: 1, vy: mode === 'dive' ? -0.01 : 0, mode: mode === 'warn' ? 'rise' : mode };
      snap(`things/${name}.png`, [-125, -120, 125, 125], 1.3, g => node(58).paint(g));
    }
    game.extras.bird = null;
    // The scenery behind the play area: each layer's props already hazed by the water in front of them.
    const reefStage = ZONES[0].stage, water = reefStage.spot.water, waterAt = (y) => scenery.waterAt(water, y), base = -WORLD.y - 50;
    let s2 = 11;
    const R = (a, b) => a + ((s2 = (s2 * 16807) % 2147483647) / 2147483647) * (b - a);
    const corals = [0xff6f91, 0xff9f43, 0xb36bff, 0xffd166, 0x2fd6a8, 0xff5e5e];
    const pick = () => corals[Math.floor(R(0, corals.length))];
    const prop = {
      branch: () => sc.sprite(330, 270, 0.9, g => sc.branchCoral(g, R, pick())),
      brain: () => sc.sprite(220, 100, 1, g => sc.brainCoral(g, R, pick())),
      tube: () => sc.sprite(190, 180, 1, g => sc.tubeCoral(g, R, pick())),
      fan: () => sc.sprite(300, 170, 0.8, g => sc.fanCoral(g, R, pick())),
      weed: () => sc.sprite(200, 240, 0.8, g => sc.weed(g, R, [0x3fae5a, 0x5cbf52, 0x2f9868][Math.floor(R(0, 3))])),
      anemone: () => sc.sprite(170, 110, 1, g => sc.anemone(g, R, pick())),
      rock: () => sc.sprite(280, 190, 0.8, g => sc.boulder(g, R, 0x6f8796, 115, 62, 0.62, false)),
      spire: () => sc.sprite(360, 900, 0.5, g => sc.spire(g, R, 0x6d8798, pick())),
    };
    const sc = scenery;
    const put = (name, sp) => { files[`${name}.webp`] = sp.c.toDataURL('image/webp', 0.85); sizes[name] = [sp.w, sp.h, 0, sp.h / 2]; };
    for (const [kind, make] of Object.entries(prop)) {
      const sharp = make();
      sc.LAYERS.forEach((layer, i) => put(`back/${kind}${i}`, sc.haze(sharp, waterAt(kind === 'spire' ? 0 : base + 300), layer.fade)));
    }
    for (let i = 0; i < 3; i++) put(`back/cloud${i}`, sc.sprite(640, 300, 0.7, g => sc.cloud(g, R)));
    for (let i = 0; i < 2; i++) put(`back/coast${i}`, sc.sprite(1100, 260, 0.6, g => sc.headland(g, R, false)));
    // The skill tree's icons, white, so the game can tint them.
    for (const name of new Set(SKILLS.flatMap(b => [b.emblem, ...b.nodes.map(n => n.icon)]))) {
      const img = new Image(), svg = glyph(name).replace('<svg ', '<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" color="#ffffff" ');
      await new Promise((done, fail) => { img.onload = done; img.onerror = fail; img.src = `data:image/svg+xml,${encodeURIComponent(svg)}`; });
      const c = document.createElement('canvas');
      c.width = c.height = 64;
      c.getContext('2d').drawImage(img, 0, 0);
      files[`icons/${name}.png`] = c.toDataURL();
    }
    const data = {
      sizes,
      skills: SKILLS, rowCost: ROW_COST, combos: COMBOS,
      classes: CLASSES.map(c => ({ key: c.key, name: c.name, desc: c.desc, mods: c.mods, free: c.free, unlock: c.unlock, shape: c.spec.shape })),
      apex: { ...APEX, ...ZONES[0].apex, spec: undefined }, oyster: OYSTER, pickups: PICKUPS, extras: EXTRAS, growFish: { ...EXTRAS.grow.fish, rank: 0, group: null, puffBy: 0 },
      shards: SHARDS, pearlsPerPoint: PEARLS_PER_POINT, shardsPerZone: LEVELS_PER_ZONE, worldY: STAGE.depth,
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
  fs.writeFileSync(path.join(root, 'data/reef.json'), JSON.stringify(data, null, 1).replace(/×/g, 'x') + '\n');
  console.log(Object.keys(files).length, 'images and data/reef.json saved');
  await browser.close();
  srv.close();
})();
