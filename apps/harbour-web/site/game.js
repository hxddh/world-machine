// Draws what the harbour's own code (wasm.js) says there is, and tells it
// where it was touched. Nothing about the game is decided here.
(async () => {
  const $ = q => document.querySelector(q);
  const sea = $('#sea'), pen = sea.getContext('2d', { alpha: false });
  const keep = {
    get: name => { try { return localStorage.getItem('harbour.' + name) } catch { return null } },
    set: (name, value) => { try { localStorage.setItem('harbour.' + name, value); return true } catch { return false } },
  };
  const bytes = Uint8Array.from(atob(HARBOUR_WASM), c => c.charCodeAt(0));
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const wasm = instance.exports;
  const heard = new TextDecoder();
  const told = at => heard.decode(new Uint8Array(wasm.memory.buffer, at, wasm.told_size()));
  const ask = at => JSON.parse(told(at));

  const LANGS = ['zh', 'en', 'ja'], NAMES = ['中文', 'English', '日本語'];
  const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
  let lang = keep.get('lang');
  if (!LANGS.includes(lang)) lang = LANGS.find(l => (navigator.language || 'zh').startsWith(l)) || 'en';
  let sound = keep.get('sound') !== 'off', music = keep.get('music') !== 'off';

  let sorry = '', until = 0;
  // Words over the harbour for a while: something that cannot be done.
  const tell = name => { sorry = name; until = performance.now() + 9000 };
  const begin = (save, wake = true) => {
    let text = new Uint8Array(), broken = false;
    if (save) {
      try { text = save[0] === '{' ? new TextEncoder().encode(save) : Uint8Array.from(atob(save), c => c.charCodeAt(0)) }
      catch { broken = true }
    }
    const at = text.length ? wasm.room(text.length) : 0;
    if (text.length) new Uint8Array(wasm.memory.buffer).set(text, at);
    (wake ? wasm.begin : wasm.reload)(Date.now() % 1e9 + Math.random() * 1e6 | 0, at, text.length, LANGS.indexOf(lang), calm ? 1 : 0);
    // One that cannot be read is put aside, not lost.
    if (broken || wasm.lost()) keep.set('save.aside', save);
  };
  begin(keep.get('save'));

  // The morning a friend sent is told after the # of the address.
  function opened() {
    let hash = location.hash.slice(1, 300);
    try { hash = decodeURIComponent(hash) } catch {}
    const name = new TextEncoder().encode(hash);
    if (!name.length) return false;
    const at = wasm.room(name.length);
    new Uint8Array(wasm.memory.buffer).set(name, at);
    if (!wasm.visit(at, name.length)) tell('badlink');
    try { history.replaceState(null, '', location.pathname + location.search) } catch {}
    return true;
  }
  opened(); addEventListener('hashchange', () => { if (opened()) open(null) });
  // The browser is asked not to clear the harbour away by itself.
  navigator.storage?.persist?.().catch(() => {});
  // Once it has been opened, the page opens without a connection.
  if (location.protocol !== 'file:') navigator.serviceWorker?.register('sw.js').catch(() => {});
  let adds = null;
  addEventListener('beforeinstallprompt', e => { e.preventDefault(); adds = e });

  // ---- strokes ----
  const round = new Map();
  function glow(r, g, b) {
    const key = (r >> 3) + ',' + (g >> 3) + ',' + (b >> 3);
    let made = round.get(key);
    if (!made) {
      made = document.createElement('canvas'); made.width = made.height = 96;
      const on = made.getContext('2d'), run = on.createRadialGradient(48, 48, 0, 48, 48, 48);
      for (const [at, much] of [[0, 1], [.25, .55], [.5, .24], [.75, .07], [1, 0]]) run.addColorStop(at, `rgba(${r | 0},${g | 0},${b | 0},${much})`);
      on.fillStyle = run; on.fillRect(0, 0, 96, 96);
      round.set(key, made);
    }
    return made;
  }
  const strokes = at => new Float32Array(wasm.memory.buffer, at, wasm.floats_size());
  function draw(on, s) {
    const size = s.length;
    let i = 0;
    const ink = () => { const c = `rgba(${s[i] | 0},${s[i + 1] | 0},${s[i + 2] | 0},${s[i + 3].toFixed(3)})`; i += 4; return c };
    const trace = () => {
      on.beginPath();
      for (let n = s[i++]; n > 0; n--) switch (s[i++]) {
        case 0: on.moveTo(s[i++], s[i++]); break;
        case 1: on.lineTo(s[i++], s[i++]); break;
        case 2: on.bezierCurveTo(s[i++], s[i++], s[i++], s[i++], s[i++], s[i++]); break;
        default: on.closePath();
      }
    };
    on.lineCap = on.lineJoin = 'round';
    while (i < size) switch (s[i++]) {
      case 0: on.fillStyle = ink(); trace(); on.fill(); break;
      case 1: {
        const from = ink(), to = ink(), run = on.createLinearGradient(s[i++], s[i++], s[i++], s[i++]);
        run.addColorStop(0, from); run.addColorStop(1, to);
        on.fillStyle = run; trace(); on.fill(); break;
      }
      case 2: on.lineWidth = s[i++]; on.strokeStyle = ink(); trace(); on.stroke(); break;
      case 3: {
        const x = s[i++], y = s[i++], r = s[i++], image = glow(s[i], s[i + 1], s[i + 2]);
        on.globalAlpha = Math.min(1, s[i + 3]); i += 4;
        on.drawImage(image, x - r, y - r, r * 2, r * 2); on.globalAlpha = 1; break;
      }
    }
  }

  // ---- the place, which stands still: painted once, by day and by night ----
  let laid = null;
  let dots = 1, most = 2, wide = 0, high = 0;
  function lay(season, box, night) {
    const key = season + ':' + box.map(v => v.toFixed(2)).join() + ':' + dots;
    let it = laid;
    if (!it || it.key !== key) it = laid = { key, box, sheets: [] };
    if (!it.sheets[night]) {
      const [l, t, r, f, scale] = box, sheet = document.createElement('canvas');
      const k = Math.min(scale * dots, 4096 / Math.max(1, r - l), Math.sqrt(12e6 / Math.max(1, (r - l) * (f - t))));
      sheet.width = Math.max(1, Math.ceil((r - l) * k)); sheet.height = Math.max(1, Math.ceil((f - t) * k));
      const on = sheet.getContext('2d');
      on.setTransform(k, 0, 0, k, -l * k, -t * k);
      draw(on, strokes(wasm.place(night, l, t, r, f)));
      it.sheets[night] = sheet; it.k = k;
    }
    return it;
  }
  function put(it, night) {
    const [l, t] = it.box;
    pen.drawImage(it.sheets[night], l, t, it.sheets[night].width / it.k, it.sheets[night].height / it.k);
  }

  const pins = $('#pins'), pool = { pin: [], said: [] };
  function size() {
    wide = Math.max(1, innerWidth); high = Math.max(1, innerHeight);
    dots = Math.min(devicePixelRatio || 1, most, Math.sqrt(12e6 / (wide * high)));
    sea.width = Math.max(1, Math.round(wide * dots)); sea.height = Math.max(1, Math.round(high * dots));
    const k = Math.min(1.35, Math.max(.86, Math.min(high / 860, wide / 1280)));
    document.documentElement.style.setProperty('--k', k);
    for (const list of Object.values(pool)) for (const it of list) it.size = null;
    wasm.resize(wide, high);
    laid = null;
  }
  addEventListener('resize', () => { if (innerWidth !== wide) most = 2; size() }); size();

  // ---- words ----
  let words;
  const say = () => {
    document.documentElement.lang = lang;
    wasm.speak(LANGS.indexOf(lang)); words = ask(wasm.words()); document.title = words.title;
    const set = $('#toset'); set.setAttribute('aria-label', words.settings); set.firstChild.textContent = words.settings; $('#skip').textContent = words.skip;
    sea.setAttribute('aria-label', words.harbour);
  };
  say();
  function show(kind, all, above) {
    all.forEach((one, i) => {
      let it = pool[kind][i];
      if (!it) { it = pool[kind][i] = document.createElement('div'); pins.append(it) }
      const name = 'card ' + kind + (one.red ? ' red' : '') + (one.dim ? ' dim' : '');
      if (it.className !== name) it.className = name;
      if (it.textContent !== one.words) { it.textContent = one.words; it.size = null }
      it.hidden = false;
      it.size ||= [it.offsetWidth, it.offsetHeight];
      const [w, h] = it.size, x = Math.max(6, Math.min(wide - w - 6, one.x - w / 2));
      it.style.transform = `translate(${x.toFixed(1)}px,${Math.max(4, above ? one.y - h : Math.min(one.y, high - h - 4)).toFixed(1)}px)`;
    });
    for (let i = all.length; i < pool[kind].length; i++) pool[kind][i].hidden = true;
  }
  const text = (q, words) => { const it = $(q); if (it.textContent !== words) it.textContent = words };

  // ---- pictures ----
  function picture(canvas, scene) {
    const w = canvas.width, h = canvas.height, at = wasm.picture(scene, w, h);
    canvas.getContext('2d').putImageData(new ImageData(new Uint8ClampedArray(wasm.memory.buffer.slice(at, at + w * h * 4)), w, h), 0, 0);
  }
  function download(blob, name) {
    const url = URL.createObjectURL(blob), a = document.createElement('a');
    a.href = url; a.download = name; document.body.append(a); a.click(); a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 10000);
  }

  // ---- panels ----
  let over = null, state, was = '', from = null, holds = null;
  const open = name => {
    if (name && !over) from = document.activeElement;
    if (name) holds = null;
    for (const it of ['album', 'look', 'set']) {
      $('#' + it).hidden = it !== name && !(name === 'look' && it === 'album' && lookFrom);
      $('#' + it).inert = it !== name;
    }
    // What is behind a panel is out of reach.
    for (const it of ['#sea', '#top', '#skip', '#done']) $(it).inert = !!name;
    if (name !== 'look') plain();
    const back = over === 'look' && name === 'album';
    over = name; wasm.cover(name ? 1 : 0);
    if (back) lastTile?.focus({ preventScroll: true });
    else if (name && !$('#' + name).contains(document.activeElement)) $('#' + name).focus({ preventScroll: true });
    // What is said after a chain is there again.
    if (!name) { was = ''; (from?.isConnected && from !== document.body ? from : sea).focus({ preventScroll: true }) }
  };
  let lookFrom = false, lastTile = null;
  const buttons = (row, all) => { row.replaceChildren(...all.map(([label, act, strong]) => { const b = document.createElement('button'); b.textContent = label; if (strong) b.className = 'strong'; b.onclick = act; return b })) };

  let queue = [];
  const watch = new IntersectionObserver(all => { for (const it of all) if (it.isIntersecting) { watch.unobserve(it.target); queue.push(it.target) } }, { rootMargin: '200px' });
  function album() {
    lookFrom = false; queue = [];
    $('#album h1').textContent = state.count;
    $('#postcard').textContent = words.postcard;
    $('#close-album').textContent = words.back;
    const { seen, unseen, later } = ask(wasm.album());
    const tile = scene => {
      const page = ask(wasm.page(scene)), tile = document.createElement(page.seen ? 'button' : 'div'), shot = document.createElement('canvas');
      [shot.width, shot.height] = page.seen ? [480, 400] : [168, 140]; shot.scene = scene;
      tile.className = 'tile' + (page.seen ? ' seen' : '');
      // A full stop would be on a line by itself.
      const b = document.createElement('b'), span = document.createElement('span'); span.textContent = page.words.replace(/。$/, '');
      if (page.seen) { b.textContent = page.title; tile.append(shot, b, span); tile.onclick = () => { lookFrom = true; lastTile = tile; look(scene) } }
      else tile.append(shot, span);
      watch.observe(shot);
      return tile;
    };
    $('#seen').replaceChildren(...seen.map(tile)); $('#unseen').replaceChildren(...unseen.map(tile));
    $('#album h2').textContent = words.note; $('#album h2').hidden = !unseen.length;
    $('#later').textContent = later || ''; $('#later').hidden = !later;
    open('album'); $('#tiles').scrollTop = 0;
  }
  const letters = {};
  let fontLoad = Promise.resolve();
  // The typeface of the words in a moving picture: only fetched for one, serialized so globals never collide.
  const typeface = () => {
    const l = lang;
    return letters[l] ||= (fontLoad = fontLoad.catch(() => {}).then(() => new Promise((done, fail) => {
      const it = document.createElement('script');
      it.src = `fonts/${l}.js`;
      it.onerror = () => { delete letters[l]; fail() };
      it.onload = () => done(Uint8Array.from(atob(HARBOUR_LETTERS), c => c.charCodeAt(0)));
      document.head.append(it);
    })));
  };
  // Makes the picture that is looked at move, a little at a time, and then
  // offers it: to another app where there is a way to, or as a file.
  async function moving(scene, title, button) {
    const shown = still, name = title.replace(/[/\\:*?"<>|]/g, '') + '.gif';
    button.disabled = true;
    try {
      const file = await typeface();
      if (shown !== still) return;
      const at = wasm.room(file.length);
      new Uint8Array(wasm.memory.buffer).set(file, at);
      wasm.film(scene, at, file.length);
      for (let done = 0; done < 1;) {
        const until = performance.now() + 30;
        while (done < 1 && performance.now() < until) if ((done = wasm.roll()) < 0) throw 0;
        button.textContent = Math.floor(done * 100) + '%';
        await new Promise(next => setTimeout(next));
        if (shown !== still) return;
      }
    } catch { if (shown === still) { button.textContent = words.moving; button.disabled = false } return }
    const at = wasm.film_file(), made = new Uint8Array(wasm.memory.buffer).slice(at, at + wasm.bytes_size());
    const gif = new File([made], name, { type: 'image/gif' }), url = URL.createObjectURL(gif);
    const image = $('#look img'); image.src = url; image.alt = title; image.hidden = false; $('#look canvas').hidden = true;
    for (const it of ['h2', 'p', '.why']) $('#look ' + it).hidden = true; // It says them itself.
    const sends = !!navigator.canShare?.({ files: [gif] });
    button.textContent = sends ? words.send : words.moving; button.disabled = false;
    const give = () => {
      if (sends) return navigator.share({ files: [gif] }).catch(() => {});
      const a = document.createElement('a'); a.href = url; a.download = name; document.body.append(a); a.click(); a.remove();
    };
    button.onclick = give;
    if (!sends) give(); // Sending waits for a press of its own.
  }
  // The address that shows a friend today, for them to try.
  async function invite(button) {
    const url = location.href.split('#')[0] + '#' + told(wasm.invite());
    if (navigator.share) return navigator.share({ url }).catch(() => {});
    try { await navigator.clipboard.writeText(url); button.textContent = words.invited } catch { prompt(words.invite, url) }
  }
  let still = 0;
  function plain() {
    still++;
    const image = $('#look img');
    if (image.src) { URL.revokeObjectURL(image.src); image.removeAttribute('src') }
    image.hidden = true; $('#look canvas').hidden = false;
    for (const it of ['h2', 'p', '.why']) $('#look ' + it).hidden = false;
  }
  function look(scene) {
    plain();
    const page = ask(wasm.page(scene));
    picture($('#look canvas'), scene);
    $('#look h2').textContent = page.title; $('#look p').textContent = page.words; $('#look .why').textContent = page.why;
    const again = [words.again, () => { lookFrom = false; open(null); sea.focus({ preventScroll: true }); wasm.again(scene) }];
    buttons($('#look .row'), [[words.moving, e => moving(scene, page.title, e.currentTarget)], ...(state.again ? [again] : []), [words.toalbum, () => { lookFrom = false; open('album') }, true]]);
    open('look');
  }
  // What came of it, and what there is to do about it.
  function done({ title, page, trail, scene }, visit) {
    const [first, second] = $('#done').querySelectorAll('p'), shot = $('#done canvas');
    $('#done h2').textContent = title;
    first.textContent = page; first.hidden = !page;
    second.replaceChildren(...trail.flatMap(name => { const it = document.createElement('span'); it.textContent = name; return [it, document.createElement('wbr')] })); second.hidden = !trail.length;
    shot.hidden = scene === null; if (scene !== null) picture(shot, scene);
    const next = [[words.next, words.turn, words.yours][visit], () => wasm.go_on(), true];
    const send = [visit ? words.reply : words.invite, e => invite(e.currentTarget)];
    buttons($('#done nav'), visit === 1 ? [next] : visit ? [send, next] : [[words.more, () => wasm.once_more()], send, next]);
  }
  function exportSave() {
    const at = wasm.export_save(), bytes = new Uint8Array(wasm.memory.buffer).slice(at, at + wasm.bytes_size());
    download(new Blob([bytes], { type: 'application/json' }), 'Harbour.world');
  }
  function settings(sure) {
    lookFrom = false;
    // Everything in it is made anew: the keyboard stays where it was.
    const at = [...$('#set').querySelectorAll('button')].indexOf(document.activeElement);
    const row = (label, all) => {
      const name = document.createElement('span'), box = document.createElement('div'); name.textContent = label; buttons(box, all);
      box.setAttribute('role', 'group'); box.setAttribute('aria-label', label);
      if (all.length > 1) [...box.children].forEach((it, i) => it.setAttribute('aria-pressed', !!all[i][2]));
      return [name, box];
    };
    const flip = (label, on, set) => row(label, [[words.on, () => { set(true); listen(); settings() }, on], [words.off, () => { set(false); listen(); settings() }, !on]]);
    $('#set .set').replaceChildren(
      ...row(words.language, LANGS.map((l, i) => [NAMES[i], () => { lang = l; keep.set('lang', l); say(); settings() }, l === lang])),
      ...flip(words.sound, sound, on => { sound = on; keep.set('sound', on ? 'on' : 'off') }),
      ...flip(words.music, music, on => { music = on; keep.set('music', on ? 'on' : 'off') }));
    // Where there is a home screen, and this is not opened from it.
    const how = $('#set .how'); how.hidden = true;
    if (!matchMedia('(display-mode: standalone)').matches && !navigator.standalone) {
      if (adds) $('#set .set').append(...row(words.home, [[words.add, () => { adds.prompt(); adds = null; settings() }]]));
      else if (matchMedia('(pointer: coarse)').matches && location.protocol !== 'file:') { how.textContent = words.how; how.hidden = false }
    }
    $('#set .sure').textContent = words.sure; $('#set .sure').hidden = sure !== true;
    buttons($('#set .row'), sure === true
      ? [[words.cancel, () => settings()], [words.yes, () => { begin(''); listen(); open(null) }, true]]
      : [[words.export, exportSave], [words.import, () => $('#import-file').click()], [words.over, () => settings(true)], [words.close, () => open(null), true]]);
    $('#set a').textContent = words.licences; $('#set').setAttribute('aria-label', words.settings);
    if (over !== 'set') open('set'); else $('#set').querySelectorAll('button')[at]?.focus();
  }
  $('#import-file').onchange = async e => {
    const file = e.target.files?.[0]; e.target.value = '';
    if (!file) return;
    const raw = new Uint8Array(await file.arrayBuffer());
    const at = raw.length ? wasm.room(raw.length) : 0;
    if (raw.length) new Uint8Array(wasm.memory.buffer).set(raw, at);
    if (wasm.import_save(at, raw.length)) { listen(); open(null) }
    else { open(null); tell('importbad') }
  };
  $('#postcard').onclick = () => {
    const at = wasm.postcard(1500, 960), bytes = new Uint8Array(wasm.memory.buffer).slice(at, at + wasm.bytes_size());
    if (bytes.length) download(new Blob([bytes], { type: 'image/png' }), 'Harbour.png');
  };
  $('#toset').onclick = () => settings();
  $('#toalbum').onclick = () => { if (!state) return; state.visit ? wasm.home() : album() };
  $('#close-album').onclick = () => open(null);
  $('#skip').onclick = () => wasm.go_on();

  // ---- the hand ----
  sea.addEventListener('pointerdown', e => {
    if (over || again() || (holds !== null && holds !== e.pointerId)) return;
    e.preventDefault(); sea.focus({ preventScroll: true }); listen();
    holds = e.pointerId; try { sea.setPointerCapture(e.pointerId) } catch {}
    wasm.touch(0, e.clientX, e.clientY, +(e.pointerType !== 'mouse'));
  });
  sea.addEventListener('pointermove', e => { if (!over && (holds === null || holds === e.pointerId)) wasm.touch(1, e.clientX, e.clientY, +(e.pointerType !== 'mouse')) });
  // Only the end of a touch lets a page be heard.
  for (const name of ['pointerup', 'click']) addEventListener(name, () => listen(), true);
  for (const [name, kind] of [['pointerup', 2], ['pointercancel', 3], ['lostpointercapture', 3]]) sea.addEventListener(name, e => { if (holds === e.pointerId) { holds = null; wasm.touch(kind, e.clientX, e.clientY, +(e.pointerType !== 'mouse')) } });
  addEventListener('keydown', e => {
    if (!state || e.metaKey || e.ctrlKey || e.altKey) return;
    listen(); again();
    const key = e.key.length === 1 ? e.key.toLowerCase() : e.key;
    if (over) { if (e.key === 'Escape') { if (over === 'look' && lookFrom) { lookFrom = false; open('album') } else open(null) } return }
    if (key === 'a') state.visit || album();
    else if (e.key === 'Escape') state.held ? wasm.key(13) : settings();
    else if (e.target.tagName === 'BUTTON' && (e.key === 'Enter' || e.key === ' ')) return;
    else if (e.key >= '1' && e.key <= '9') wasm.key(+e.key);
    else if (['ArrowLeft', 'ArrowUp'].includes(e.key)) wasm.key(10);
    else if (['ArrowRight', 'ArrowDown'].includes(e.key)) wasm.key(11);
    else if (['Enter', ' '].includes(e.key)) { if (!e.repeat) wasm.key(12) }
    else return;
    e.preventDefault();
  });

  // ---- sound: a little ahead at a time, once the page has been touched ----
  let out = null, next = 0;
  function listen() {
    if (!out && sound) {
      const Out = window.AudioContext || window.webkitAudioContext;
      if (!Out) return;
      out = new Out();
    }
    if (!out) return;
    if (!sound) {
      wasm.listen(out.sampleRate, 0, +music);
      if (out.state === 'running') out.suspend().catch(() => {});
      return;
    }
    if (out.state !== 'running') out.resume().catch(() => {});
    wasm.listen(out.sampleRate, +sound, +music);
  }
  function hear() {
    if (!out || !sound || out.state !== 'running') return;
    const some = 2048;
    if (next < out.currentTime) next = out.currentTime + .03;
    for (let n = 0; n < 4 && next < out.currentTime + .16; n++) {
      const at = wasm.hear(some);
      const heard = new Float32Array(wasm.memory.buffer, at, some * 2), sheet = out.createBuffer(2, some, out.sampleRate);
      for (let side = 0; side < 2; side++) { const line = sheet.getChannelData(side); for (let i = 0; i < some; i++) line[i] = heard[i * 2 + side] }
      const it = out.createBufferSource(); it.buffer = sheet; it.connect(out.destination); it.start(next); next += some / out.sampleRate;
    }
  }
  document.addEventListener('visibilitychange', () => { if (out) document.hidden ? out.suspend() : sound && out.resume(); last = performance.now() });

  // The harbour open in another window is the one that was kept last: this
  // one is as that left it, once somebody comes back to it.
  let stale = false;
  addEventListener('storage', e => { if (e.key === 'harbour.save' && e.newValue) stale = true });
  function again() {
    if (!stale) return false;
    stale = false; begin(keep.get('save'), false); wasm.resize(wide, high); listen(); open(null);
    return true;
  }
  addEventListener('focus', again);
  document.addEventListener('visibilitychange', () => { if (!document.hidden) again() });

  function packed() {
    const at = wasm.save(), all = new Uint8Array(wasm.memory.buffer, at, wasm.bytes_size());
    let text = '';
    for (let i = 0; i < all.length; i += 8192) text += String.fromCharCode(...all.subarray(i, i + 8192));
    return btoa(text);
  }

  // ---- time ----
  let last = performance.now(), slow = 0, warned = false;
  function beat(now) {
    requestAnimationFrame(beat);
    // While the harbour only breathes, half as often is as good.
    if (state && !over && !state.lively && now - last < 30) return;
    const took = Math.max(0, now - last);
    const seconds = Math.min(.1, took / 1000); last = now;
    if (over === 'album') { hear(); const shot = queue.shift(); if (shot) picture(shot, shot.scene); return }
    if (over) { hear(); return }
    // A device that cannot keep up is given fewer dots to fill.
    slow = Math.max(0, slow + (took > 42 && took < 400 ? took : -took));
    if (slow > 900 && dots > 1) { slow = 0; most = Math.max(1, dots - .5); size() }
    // A copy: painting the place writes over them.
    const moving = strokes(wasm.tick(seconds)).slice();
    state = ask(wasm.state());
    const [l, t, , , k] = state.view, d = k * dots;
    const night = Math.min(1, state.night);
    const whole = lay(state.season, state.whole, 0);
    if (night > .004) lay(state.season, state.whole, 1);
    pen.setTransform(d, 0, 0, d, -l * d, -t * d);
    put(whole, 0); if (night > .004) { pen.globalAlpha = night; put(whole, 1); pen.globalAlpha = 1 }
    draw(pen, moving);
    hear();
    show('pin', state.labels, false); show('said', state.lines, true);
    text('#corner b', state.corner[0]); text('#corner i', state.corner[1]); text('#toalbum', state.visit ? words.yours : state.count);
    $('#corner i').hidden = !state.corner[1]; $('#toset').hidden = !!state.visit;
    const strip = $('#strip'), said = now < until ? words[sorry] : state.strip; strip.hidden = !said;
    if (said) { text('#strip', said); strip.style.top = wide < 1000 && high > 560 ? 'calc(88px + var(--t))' : 'calc(16px + var(--t))' }
    $('#skip').hidden = !['chain', 'again', 'last'].includes(state.phase);
    if (state.phase !== was) {
      was = state.phase; $('#done').hidden = was !== 'done';
      if (was === 'done') done(state.said || { title: '', page: '', trail: [], scene: null }, state.visit);
    }
    if (wasm.unsaved() && !stale && !keep.set('save', packed()) && !warned) { warned = true; tell('notkept') }
  }
  try { await Promise.race([document.fonts.load('16px "WT ' + lang + '"', '潮a'), new Promise(done => setTimeout(done, 2500))]) } catch {}
  requestAnimationFrame(now => { last = now; beat(now); $('#load').classList.add('gone') });
  window.harbour = { wasm, get state() { return state } };
})();
