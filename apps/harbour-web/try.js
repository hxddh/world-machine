// Plays the built page in a browser, as a person would, and takes pictures:
//   node apps/harbour-web/try.js SITE PICTURES [SAVES]
// SITE is what build.sh made. SAVES is a folder with `days.json` and
// `last.json`, saves some days on and on the evening the album is full.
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

  const day = async page => Number((await state(page)).corner[0].match(/\d+/)[0]);
  // Puts the first thing down somewhere, and waits until it is all over.
  async function put(page) {
    await until(page, 'morning');
    await page.keyboard.press('1'); await page.keyboard.press('Enter');
    await until(page, 'chain'); await page.click('#skip'); await until(page, 'done');
    await page.waitForTimeout(1200);
  }

  // Two days with a finger or a mouse, and the second of them once more.
  async function days(name, how) {
    const page = await open(how), touch = !!how.hasTouch;
    const hand = touch ? await page.context().newCDPSession(page) : null;
    const at = (kind, x, y) => touch
      ? hand.send('Input.dispatchTouchEvent', { type: { down: 'touchStart', move: 'touchMove', up: 'touchEnd' }[kind], touchPoints: kind === 'up' ? [] : [{ x, y }] })
      : kind === 'move' ? page.mouse.move(x, y) : page.mouse[kind]();
    await shot(page, name + '-morning');
    for (let turn = 1; turn <= 2; turn++) {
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
      if (turn === 1) await shot(page, name + '-hand');
      await at('up');
      await until(page, 'chain');
      for (let n = 1; n <= 3; n++) { await page.waitForTimeout(1900); if ((await state(page)).phase === 'chain') await shot(page, `${name}-chain${turn}${n}`) }
      await until(page, 'done'); await page.waitForTimeout(1300); await shot(page, `${name}-done${turn}`);
      if (turn === 1) { await page.click('#done nav .strong'); await page.waitForFunction(() => harbour.state.phase === 'morning' && harbour.state.corner[0].includes('2')) }
    }
    const kept = await state(page);
    await page.click('#done nav button:first-child'); await until(page, 'morning');
    must(await day(page) === 2 && JSON.stringify((await state(page)).labels.map(label => label.words)) !== '[]', `${name}: the day was not had again`);
    await page.reload(); await page.waitForFunction(() => window.harbour?.state);
    must((await state(page)).count === kept.count && await day(page) === 2, `${name}: the day was not kept`);
    await page.context().close();
  }

  const desk = { viewport: { width: 1280, height: 800 }, locale: 'zh-CN' };
  const phone = { viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true, locale: 'zh-CN' };
  const side = { ...phone, viewport: { width: 844, height: 390 }, locale: 'ja-JP' };

  // The album, a page of it, and that as a moving picture.
  async function album() {
    let page = await open(desk, 'days.json');
    await shot(page, 'later'); await page.click('#toalbum'); await page.waitForTimeout(1500); await shot(page, 'album');
    const [card] = await Promise.all([page.waitForEvent('download', { timeout: 30000 }), page.click('#postcard')]);
    must(/\.png$/.test(card.suggestedFilename()), `not a postcard: ${card.suggestedFilename()}`);
    await card.saveAs(path.join(out, 'postcard.png'));
    await page.evaluate(() => document.querySelector('#unseen').scrollIntoView()); await page.waitForTimeout(700); await shot(page, 'rumours');
    await page.context().close();
    page = await open(phone, 'days.json');
    await page.tap('#toalbum'); await page.waitForTimeout(700); await shot(page, 'phone-album');
    await page.tap('.tile.seen >> nth=2'); await shot(page, 'picture');
    const [file] = await Promise.all([page.waitForEvent('download', { timeout: 60000 }), page.tap('#look .row button:nth-child(1)')]);
    must(await page.isVisible('#look img'), 'the picture does not move');
    await page.waitForTimeout(2500); await shot(page, 'moving');
    must(/\.gif$/.test(file.suggestedFilename()), `not a moving picture: ${file.suggestedFilename()}`);
    await file.saveAs(path.join(out, 'moving.gif'));
    await page.tap('#look .row button:nth-child(2)'); await until(page, 'again'); await page.tap('#skip'); await until(page, 'morning');
    await page.context().close();
  }

  // What one player sends, another is shown, tries, and sends back.
  async function friends() {
    let page = await open({ ...desk, permissions: ['clipboard-read', 'clipboard-write'] }, 'days.json');
    await put(page); await page.click('#done nav button:nth-child(2)');
    await page.waitForTimeout(200); await shot(page, 'sent');
    const link = await page.evaluate(() => navigator.clipboard.readText());
    must(/#\d+\.\w*\.\w{3}\.\w\w\.\w*$/.test(link), `not a link to a morning: ${link}`);
    await page.context().close();
    page = await (await browser.newContext(phone)).newPage();
    await page.goto(link); await page.waitForFunction(() => window.harbour?.state);
    must((await state(page)).phase === 'chain' && (await state(page)).visit === 1, 'what was sent is not shown');
    await page.waitForTimeout(1500); await shot(page, 'opened');
    await until(page, 'done'); await page.waitForTimeout(1000); await shot(page, 'opened-done');
    await page.tap('#done nav .strong'); await until(page, 'morning');
    await page.waitForTimeout(900); await shot(page, 'your-turn');
    await put(page); await shot(page, 'versus');
    must((await state(page)).visit === 2, 'the turn was not taken');
    await page.tap('#done nav .strong'); await until(page, 'morning');
    must(!page.url().includes('#') && await day(page) === 1 && (await state(page)).count.includes(' 0/'), 'a friend\'s harbour was kept');
    // It opens again without a connection, where it was.
    await page.tap('#toset'); await page.waitForTimeout(200); await shot(page, 'settings');
    await page.waitForFunction(async () => (await navigator.serviceWorker.ready).active?.state === 'activated');
    await page.reload(); await page.waitForFunction(() => navigator.serviceWorker.controller);
    await page.context().setOffline(true); await page.reload();
    await page.waitForFunction(() => window.harbour?.state?.phase === 'morning');
    await page.context().setOffline(false);
    await page.context().close();
  }

  // Nothing that was kept is lost, and what cannot be done is said.
  async function careful() {
    const kept = page => page.evaluate(() => localStorage.getItem('harbour.save'));
    const strip = page => page.waitForSelector('#strip', { timeout: 5000 }).then(it => it.textContent());
    // The same harbour in two windows is the one played last.
    let page = await open({ ...desk, locale: 'en-US' }, 'days.json');
    const other = await page.context().newPage();
    await other.goto(url); await other.waitForFunction(() => window.harbour?.state);
    await put(other);
    const left = await kept(other);
    await page.bringToFront(); await page.evaluate(() => dispatchEvent(new Event('focus')));
    await page.waitForTimeout(500);
    must((await state(page)).count === (await state(other)).count && (await kept(page)).length > left.length / 2, 'one window undid the other');
    // Export and import a portable .world save.
    await page.click('#toset');
    const [exported] = await Promise.all([page.waitForEvent('download', { timeout: 10000 }), page.click('#set .row button:nth-child(1)')]);
    must(/\.world$/.test(exported.suggestedFilename()), `not a world save: ${exported.suggestedFilename()}`);
    const savePath = path.join(out, 'exported.world');
    await exported.saveAs(savePath);
    await page.setInputFiles('#import-file', savePath);
    await page.waitForSelector('#set', { state: 'hidden', timeout: 3000 });
    // The keyboard stays in what is open, and comes back out of it.
    await page.focus('#toalbum'); await page.keyboard.press('Enter');
    must(await page.evaluate(() => document.activeElement.id === 'album' && document.querySelector('#sea').inert), 'the album has not the keyboard');
    await page.keyboard.press('Tab'); await page.keyboard.press('Tab'); await page.keyboard.press('Tab'); await page.keyboard.press('Enter');
    must(await page.isVisible('#look'), 'no page opened');
    await page.keyboard.press('Escape');
    must(await page.evaluate(() => document.activeElement.classList.contains('seen')), 'the keyboard lost its place');
    await page.keyboard.press('Escape');
    must(await page.evaluate(() => document.activeElement.id === 'toalbum'), 'the keyboard did not come back');
    await page.context().close();
    // A save that cannot be read is put aside.
    page = await (await browser.newContext(desk)).newPage();
    await page.addInitScript(() => localStorage.getItem('harbour.save') || localStorage.setItem('harbour.save', '{"spoiled'));
    await page.goto(url); await page.waitForFunction(() => window.harbour?.state);
    must(await page.evaluate(() => localStorage.getItem('harbour.save.aside')) === '{"spoiled', 'a spoiled save was thrown away');
    // A link with words after it leads there all the same, and a broken one says so.
    await page.evaluate(() => { location.hash = '#30.h205' });
    must(/少了一截/.test(await strip(page)), 'a broken link says nothing');
    await page.click('#toset');
    await page.evaluate(() => { location.hash = '#30.h205.xw8.x6.clock。快来' });
    await page.waitForFunction(() => harbour.state.visit === 1);
    await page.waitForSelector('#set', { state: 'hidden', timeout: 2000 });
    await page.context().close();
    // Where nothing can be kept, that is said once.
    page = await (await browser.newContext({ ...phone, viewport: { width: 320, height: 568 }, locale: 'en-US' })).newPage();
    await page.addInitScript(() => { Storage.prototype.setItem = () => { throw new Error('full') } });
    await page.goto(url);
    must(/kept/.test(await strip(page)), 'nobody said that nothing is kept');
    await page.waitForTimeout(800); await shot(page, 'small');
    const box = async it => (await page.locator(it).boundingBox());
    const [corner, top] = [await box('#corner'), await box('#top')];
    must(corner.x + corner.width < top.x, 'the day is under the buttons');
    await page.context().close();
  }

  async function last() {
    const page = await open(desk, 'last.json');
    await until(page, 'last'); await page.waitForTimeout(3000); await shot(page, 'last-night');
    await page.click('#skip'); await until(page, 'morning');
    await page.context().close();
  }
  await Promise.all([days('desk', desk), days('phone', phone), days('side', side), ...(saves ? [album(), friends(), careful(), last()] : [])]);
  await browser.close(); server.close();
  must(!wrong.length, wrong.join('\n'));
  console.log(`played: ${fs.readdirSync(out).length} pictures in ${out}`);
})().catch(error => { console.error(error.message); process.exit(1) });
