// Plays the built page in a browser, as a person would, and takes pictures:
//   node apps/harbour-web/try.js SITE PICTURES [SAVES]
// SITE is what build.sh made. SAVES is a folder with `year.json` and
// `last.json`, saves on a year's and on the album's last evening.
// Needs `playwright` (or `playwright-core`, with CHROME naming a browser).
const fs = require('fs'), http = require('http'), path = require('path');
const { chromium } = (() => { try { return require('playwright') } catch { return require('playwright-core') } })();
const [site, out, saves] = process.argv.slice(2);
const KINDS = { '.html': 'text/html', '.js': 'text/javascript', '.woff2': 'font/woff2', '.png': 'image/png', '.jpg': 'image/jpeg', '.webmanifest': 'application/manifest+json' };
const server = http.createServer((ask, answer) => {
  const file = path.join(site, ask.url.split(/[?#]/)[0].replace(/\/$/, '/index.html'));
  fs.readFile(file, (error, content) => {
    answer.writeHead(error ? 404 : 200, { 'content-type': KINDS[path.extname(file)] || 'text/plain' });
    answer.end(error ? '' : content);
  });
});
const must = (is, what) => { if (!is) throw new Error(what) };

(async () => {
  fs.mkdirSync(out, { recursive: true });
  await new Promise(done => server.listen(0, '127.0.0.1', done));
  const url = `http://127.0.0.1:${server.address().port}/`;
  const browser = await chromium.launch({ executablePath: process.env.CHROME || undefined, env: { ...process.env, LC_ALL: 'C.UTF-8' } });
  const wrong = [];
  async function open(how, save) {
    const page = await (await browser.newContext(how)).newPage();
    page.on('pageerror', error => wrong.push(error.message));
    page.on('console', said => { if (said.type() === 'error' && !/favicon/.test(said.location().url)) wrong.push(said.text()) });
    if (save) await page.addInitScript(words => { if (!localStorage.getItem('harbour.save')) localStorage.setItem('harbour.save', words) }, fs.readFileSync(path.join(saves, save), 'utf8'));
    await page.goto(url);
    await page.waitForFunction(() => window.harbour?.state);
    return page;
  }
  const state = page => page.evaluate(() => harbour.state);
  const until = (page, phase) => page.waitForFunction(phase => harbour.state.phase === phase, phase, { timeout: 60000 });
  const shot = (page, name) => page.screenshot({ path: path.join(out, name + '.png') });

  // Two days with a finger or a mouse: whatever is offered goes to a spot
  // where the page shows something, by trying them.
  async function days(name, how) {
    const page = await open(how), touch = !!how.hasTouch;
    const hand = touch ? await page.context().newCDPSession(page) : null;
    const at = (kind, x, y) => touch
      ? hand.send('Input.dispatchTouchEvent', { type: { down: 'touchStart', move: 'touchMove', up: 'touchEnd' }[kind], touchPoints: kind === 'up' ? [] : [{ x, y }] })
      : kind === 'move' ? page.mouse.move(x, y) : page.mouse[kind]();
    await shot(page, name + '-morning');
    for (let day = 1; day <= 2; day++) {
      await until(page, 'morning');
      const raft = (await state(page)).labels[1];
      if (!touch) await at('move', raft.x, raft.y - 30);
      await at('down', raft.x, raft.y - 30);
      // Over the middle of the quay, by way of the edge.
      for (const [x, y] of [[raft.x, raft.y - 80], [how.viewport.width * .5, how.viewport.height * .6]]) { await at('move', x, y); await page.waitForTimeout(120) }
      for (let step = 0; step < 40 && !(await state(page)).labels.some(label => label.red); step++) {
        await at('move', how.viewport.width * (.2 + .6 * (step % 8) / 7), how.viewport.height * (.75 - .06 * Math.floor(step / 8)));
        await page.waitForTimeout(40);
      }
      must((await state(page)).labels.some(label => label.red), `${name}: no spot under the hand`);
      if (day === 1) await shot(page, name + '-hand');
      await at('up');
      await page.waitForFunction(() => harbour.state.phase !== 'morning');
      const phase = (await state(page)).phase;
      if (phase === 'scene') {
        await page.waitForTimeout(3500); await shot(page, `${name}-scene${day}`);
        await until(page, 'page'); await shot(page, `${name}-page${day}`);
        await page.click('#card button');
      }
      await page.waitForFunction(day => harbour.state.phase === 'morning' && harbour.state.corner[1].includes(day), String(day + 1), { timeout: 60000 });
    }
    const kept = (await state(page)).count;
    await page.reload(); await page.waitForFunction(() => window.harbour?.state);
    must((await state(page)).count === kept, `${name}: the day was not kept`);
    await page.context().close();
  }

  const desk = { viewport: { width: 1280, height: 800 }, locale: 'zh-CN' };
  const phone = { viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true, locale: 'zh-CN' };
  const side = { ...phone, viewport: { width: 844, height: 390 }, locale: 'ja-JP' };

  // The year's end, the album, a page that moves, and the last night.
  async function later() {
    let page = await open(desk, 'year.json');
    await until(page, 'over'); await page.waitForTimeout(700); await shot(page, 'year');
    await page.click('#look .row button:nth-child(2)'); await page.waitForTimeout(1500); await shot(page, 'album');
    await page.context().close();
    page = await open(phone, 'year.json');
    await until(page, 'over'); await page.click('#look .row button:nth-child(2)');
    await page.tap('.tile.seen >> nth=2'); await shot(page, 'picture');
    const [file] = await Promise.all([page.waitForEvent('download', { timeout: 60000 }), page.tap('#look .row button:nth-child(1)')]);
    must(await page.isVisible('#look img'), 'the picture does not move');
    await page.waitForTimeout(2500); await shot(page, 'moving');
    must(/\.gif$/.test(file.suggestedFilename()), `not a moving picture: ${file.suggestedFilename()}`);
    await file.saveAs(path.join(out, 'moving.gif'));
    await page.context().close();
    // What one player sends, another is shown, and their tide brings.
    page = await open({ ...desk, permissions: ['clipboard-read', 'clipboard-write'] }, 'year.json');
    await until(page, 'over'); await page.click('#look .row button:nth-child(2)');
    await page.click('.tile.seen >> nth=0'); await page.click('#look .row button:nth-child(2)');
    await page.waitForTimeout(200); await shot(page, 'sent');
    const link = await page.evaluate(() => navigator.clipboard.readText());
    must(/#[a-z]+\.[a-z]+\.[1-4]$/.test(link), `not a link to a scene: ${link}`);
    await page.context().close();
    page = await (await browser.newContext(phone)).newPage();
    await page.goto(link); await page.waitForFunction(() => window.harbour?.state);
    must((await state(page)).phase === 'sent', 'what was sent is not shown');
    await page.waitForTimeout(3500); await shot(page, 'opened');
    await until(page, 'read'); await page.waitForTimeout(300); await shot(page, 'opened-page');
    await page.tap('#card button'); await until(page, 'morning');
    await page.waitForTimeout(900); await shot(page, 'washed-up');
    must(!page.url().includes('#') && /"sent"|"bottle"/.test(await page.evaluate(() => localStorage.getItem('harbour.save'))), 'nothing washed up');
    must((await state(page)).count.includes('0/'), 'a scene from elsewhere became a page of the album');
    // It opens again without a connection, where it was.
    await page.tap('#toset'); await page.waitForTimeout(200); await shot(page, 'settings');
    await page.waitForFunction(async () => (await navigator.serviceWorker.ready).active?.state === 'activated');
    await page.reload(); await page.waitForFunction(() => navigator.serviceWorker.controller);
    await page.context().setOffline(true); await page.reload();
    await page.waitForFunction(() => window.harbour?.state?.phase === 'morning');
    await page.context().setOffline(false);
    await page.context().close();
    page = await open(desk, 'last.json');
    await until(page, 'last'); await page.waitForTimeout(3000); await shot(page, 'last-night');
    await until(page, 'over'); await page.waitForTimeout(300); await shot(page, 'last-picture');
    await page.click('#look .row button.strong'); await until(page, 'morning');
    await page.context().close();
  }
  await Promise.all([days('desk', desk), days('phone', phone), days('side', side), ...(saves ? [later()] : [])]);
  await browser.close(); server.close();
  must(!wrong.length, wrong.join('\n'));
  console.log(`played: ${fs.readdirSync(out).length} pictures in ${out}`);
})().catch(error => { console.error(error.message); process.exit(1) });
