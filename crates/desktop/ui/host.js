/* Connects the interface to the program behind it: saved settings, real dates, own pictures and the wallpaper service.
   The interface never touches the wallpaper itself. It says what it wants once, after a change, and Rust does the rest. */
'use strict';
(async () => {
  const call = (name, args, opt) => window.__TAURI_INTERNALS__.invoke(name, args, opt);
  const KEEP = ['theme', 'cu', 'accent', 'acc', 'mode', 'sidebar', 'rail', 'cards', 'corners', 'density', 'heads', 'body', 'icon', 'shape', 'glow', 'look', 'fav', 'rfav', 'on', 'fit', 't', 'adj', 'mood', 'mood2', 'air', 'hue', 'tu', 'tf', 'vi', 've', 'pin', 'vk', 'tl', 'mine', 'note', 'dk', 'dn', 'dq', 'dw', 'wg', 'wg2', 'lays', 'cols', 'way', 'src', 'every', 'step', 'seed', 'mom', 'days', 'city', 'applied', 'view', 'sort', 'd1', 'd2', 'visit', 'dt', 'v12', 'tz', 'pa', 'fa', 'fb', 'fw', 'setup', 'prev', 'shp', 'ramNo', 'taste', 'wq', 'lockId'];
  const windows = navigator.userAgent.includes('Windows');
  const os = windows ? 'windows' : /Mac/.test(navigator.userAgent) ? 'macos' : 'linux';
  const base = windows ? 'http://riwaq.localhost/' : 'riwaq://localhost/';
  const own = o => ({ id: o.id, title: o.title, cat: 'Your wallpapers', by: 'You', res: o.width + ' × ' + o.height, ratio: Math.abs(o.width / o.height - 16 / 9) < .02 ? '16:9' : o.width / o.height > 2 ? '21:9' : 'Other', size: (o.bytes / 1e6).toFixed(1) + ' MB', kind: '', tags: 'yours', desc: 'A picture you added.', t: base + 'own/' + o.id + '-t.jpg', f: base + 'own/' + o.id + '-f.jpg', p1: base + 'own/' + o.id + '-l.jpg', co: {}, cs: [], pal: [160, 40, 38, 40], own: true });
  const b = await call('boot');
  let app = null, uiTimer = 0, applyTimer = 0, lookTimer = 0, checkTimer = 0, lastUi = '', lastWish = '', lastLook = '', dhikr = null, skyFor = '', boot = b.autostart;

  const place = s => CITIES.find(c => c[0] === s.city) || CITIES[0];
  /* a widget in the service's words. `seen` makes it larger and clearer when large text is on */
  const item = (kind, z0, s, display = null) => { const z = seen(z0, s); return { kind, x: z.x, y: z.y, align: z.al, scale: z.sc, opacity: z.op, fade: z.tr, font: s.fw, display }; };
  const widget = (display, wg, s) => Object.entries(wg).filter(([, z]) => z.on).map(([kind, z]) => item(kind, z, s, display));


  /* the texts of the mood when they take turns. The first one is due when the clock's count of turns can be divided by their number */
  const turns = (s, v) => s.ve && !s.pin && v.length > 1 ? v.map((_, i) => v[((i + s.vi) % v.length + v.length) % v.length]) : [];

  /* everything the wallpaper service needs to know, in its own words. See State in crates/core */
  const wish = s => {
    const v = vlist(s), c = place(s), n = b.displays.length, text = v[vidx(s, v.length)];
    const apart = s.t.wper && n > 1;
    const widgets = apart ? Array.from({ length: n }, (_, i) => widget(String(i + 1), i === 1 ? s.wg2 : s.wg, s)).flat() : widget(null, s.wg, s);
    const g = guests(s, s.wg), come = l => l.map(z => item(z.kind, z, s));
    const hearts = W.filter(x => s.fav[x.id]).map(x => x.id);
    return {
      running: !!s.t.svc, displays: { 1: s.on[1], 2: s.on[2] }, mirror: !!s.t.mirror, fit: s.fit, widgets_on: !!s.t.widgets, translation: !!s.t.vtr, bangla: s.tl === 'bn', arabic_font: s.fa, bangla_font: s.fb,
      zone: s.tz, tray: !!s.t.tray, all_prayers: s.pa === 'all', ramadan: { soon: come(g.soon), month: come(g.month) },
      pool: hearts.length > 1 ? hearts : W.filter(x => !x.own && liked(s, x)).map(x => x.id),
      widgets: s.t.refl ? widgets : widgets.filter(w => w.kind !== 'verse'),
      verse: { mood: text.g, reference: text.ref }, texts: { every: s.ve, list: turns(s, v).map(x => ({ mood: x.g, reference: x.ref })) }, note: s.note, dhikr_turns: dhOn(s), dhikr_words: Object.keys(s.dw).filter(k => s.dw[k]), hijri_adjust: s.adj,
      city: { name: c[0], lat: c[1], lon: c[2] },
      fahrenheit: s.tu === 'f',
      hour12: s.tf === '12',
      shuffle: s.way === 'list' ? { every: s.every, pictures: playIds(s) } : { every: 0, pictures: [] },
      moments: s.way === 'day' ? Object.fromEntries(Object.keys(PTN).map(k => [k, momIds(s, k)])) : {},
      seasons: seasonsOf(s),
      season_text: !!((s.t.cal || s.t.ram) && s.t.refl),
    };
  };

  /* the title bar and the icon of this window follow the theme */
  const dress = s => {
    const v = vars(s), h = TG(s), look = { bar: v['--sd'], text: v['--tx'], dark: !!h.dark }, svg = logoSvg(s, 128);
    const key = JSON.stringify(look) + svg;
    if (key === lastLook) return;
    lastLook = key; clearTimeout(lookTimer);
    lookTimer = setTimeout(() => {
      call('dress', look).catch(() => {});
      if (s.icon === 1) return void call('icon', new Uint8Array(0)).catch(() => {});
      const m = new Image();
      m.onload = () => { const c = document.createElement('canvas'); c.width = c.height = 128; const x = c.getContext('2d'); x.drawImage(m, 0, 0); call('icon', new Uint8Array(x.getImageData(0, 0, 128, 128).data.buffer)).catch(() => {}); };
      m.src = 'data:image/svg+xml,' + encodeURIComponent(svg);
    }, 150);
  };

  /* asks how the service is doing. Every two seconds while the numbers are on the screen, and once after a change */
  let told = null;
  const check = async () => {
    const u = await call('usage');
    window.RIWAQ_HOST.usage = u.alive ? { cpu: u.cpu < .1 ? 'Under 0.1%' : u.cpu.toFixed(1) + '%', mem: (u.memory / 1e6).toFixed(0) + ' MB' } : { cpu: 'Not running', mem: 'Not running' };
    if (u.error && u.error !== told) app.say('The wallpaper could not be shown. ' + u.error);
    told = u.error;
  };

  window.RIWAQ_HOST = {
    base, os, version: b.version, ui: b.ui, displays: b.displays.length ? b.displays : [{ width: 1920, height: 1080 }], usage: { cpu: '', mem: 'Starting' }, facts: null, sky: null,
    /* the weather, only while its widget is on. The answer is kept for an hour, so asking often costs nothing */
    async look(s) {
      if (!s.t.widgets || ![s.wg, s.t.wper ? s.wg2 : {}].some(g => g.weather && g.weather.on)) return void (skyFor = '');
      const c = place(s);
      skyFor = c[0];
      const sky = await call('weather', { city: { name: c[0], lat: c[1], lon: c[2] } }).then(w => ({ ...w, city: c[0] }), () => ({ error: true }));
      if (skyFor !== c[0]) return;
      this.sky = sky;
      app.setState({});
    },
    async refresh() {
      await Promise.resolve();
      const s = app ? app.state : { adj: b.ui?.adj || 0, city: b.ui?.city, tz: b.ui?.tz };
      const c = place(s);
      this.facts = await call('today', { adjust: s.adj, lat: c[1], lon: c[2], zone: s.tz || '' });
      if (app) { app.setState({}); this.look(s); }
    },
    async addOwn(file, title) { return own(await call('add_own', await file.arrayBuffer(), { headers: { 'x-title': encodeURIComponent(title) } })); },
    removeOwn: id => call('remove_own', { id, removed: true }),
    restoreOwn: id => call('remove_own', { id, removed: false }),
    exportTheme: theme => call('export_theme', { theme }),
    download: (id, verse, s, tall) => call('download', { id, title: (W.find(x => x.id === id) || {}).title || id, tall: !!tall, verse, words: { translation: !!s.t.vtr, bangla: s.tl === 'bn', arabic_font: s.fa, bangla_font: s.fb, font: s.fw } }),
    lock: id => call('lock_screen', { id }),
    full: on => call('full_screen', { on }).catch(() => {}),
    link: url => call('open_link', { url }),
    /* called after every change on the page */
    sync(c) {
      app = c;
      const s = c.state;
      dress(s);
      const skyOn = s.t.widgets && [s.wg, s.t.wper ? s.wg2 : {}].some(g => g.weather && g.weather.on);
      if (skyOn ? skyFor !== place(s)[0] : skyFor) this.look(s);
      if (s.dn + s.dk !== dhikr) { dhikr = s.dn + s.dk; call('count', { to: { word: s.dn, n: s.dk } }).catch(() => {}); }
      if (!!s.t.boot !== boot) { boot = !!s.t.boot; call('autostart', { on: boot }).catch(e => { boot = !boot; c.setState({ t: { ...c.state.t, boot: boot ? 1 : 0 } }); c.say('This could not be changed. ' + e); }); }
      const ui = JSON.stringify(Object.fromEntries(KEEP.map(k => [k, s[k]])));
      if (ui !== lastUi) { lastUi = ui; clearTimeout(uiTimer); uiTimer = setTimeout(() => call('save_ui', { ui: JSON.parse(ui) }).catch(e => c.say('Your settings could not be saved. ' + e)), 300); }
      // nothing on the desktop changes until a wallpaper is applied or widgets are turned on
      if (!s.applied && !s.t.widgets) return;
      if (!s.applied) return c.setState({ applied: 1 });
      const w = JSON.stringify(wish(s));
      if (w !== lastWish) {
        lastWish = w; clearTimeout(applyTimer);
        applyTimer = setTimeout(() => call('apply', { wish: JSON.parse(w) }).then(() => { clearTimeout(checkTimer); checkTimer = setTimeout(check, 4000); }, e => c.say('The wallpaper could not be changed. ' + e)), 120);
      }
    },
  };

  const script = u => new Promise((ok, no) => { const e = document.createElement('script'); e.src = u; e.async = false; e.onload = ok; e.onerror = no; document.body.append(e); });
  await Promise.all(['runtime.js', ...document.body.dataset.modules.split(' ')].map(script));
  W.forEach(x => { for (const k of ['t', 'f', 'b']) if (x[k]) x[k] = base + 'lib/' + x[k].slice(6); x.p1 = base + 'lib/' + x.id + '-l.jpg'; x.tt = base + 'tall/' + x.id + '-t.jpg'; x.tp = base + 'tall/' + x.id + '-p.jpg'; });
  W.unshift(...b.own.map(own));
  await window.RIWAQ_HOST.refresh();
  if (!b.ui) window.RIWAQ_HOST.ui = { t: { boot: b.autostart ? 1 : 0 } };
  else window.RIWAQ_HOST.ui.t = { ...b.ui.t, boot: b.autostart ? 1 : 0 };
  // the counter may have been clicked on the desktop while this window was closed or behind others
  await call('count').then(c => { if (c) Object.assign(window.RIWAQ_HOST.ui, { dn: c.word, dk: c.n }); });
  start();
  /* what was chosen in the tray or the menu bar becomes the setting */
  const hand = async () => {
    const h = await call('hand');
    if (!h || !app) return;
    const s = app.state, t = { ...s.t }, o = {};
    if (h.skip) o.step = (s.step || 0) + h.skip;
    if (h.picture && W.some(x => x.id === h.picture)) Object.assign(o, { on: { 1: h.picture, 2: h.picture }, way: 'stay' });
    if (h.paused !== null) t.svc = h.paused ? 0 : 1;
    if (h.widgets !== null) t.widgets = h.widgets ? 1 : 0;
    if (h.skip || h.picture || h.paused !== null || h.widgets !== null) app.setState({ ...o, t });
  };
  const cover = async () => { const n = await call('covered'); if (n !== app.state.cover) app.setState({ cover: n, coverNo: 0 }); };
  const look = () => { hand().catch(() => {}); cover().catch(() => {}); };
  setTimeout(look, 50);
  window.addEventListener('focus', look);
  window.addEventListener('focus', () => call('count').then(c => { if (c && c.word + c.n !== dhikr) { dhikr = c.word + c.n; app.setState({ dn: c.word, dk: c.n }); } }, () => {}));

  setInterval(async () => {
    const s = app.state;
    if (document.hidden || s.page !== 'settings' || s.stab !== 'advanced') return;
    await check();
    app.setState({});
  }, 2000);
  setInterval(() => window.RIWAQ_HOST.refresh(), 600000);
})().catch(e => { document.getElementById('root').textContent = 'Riwaq could not start. ' + (e && e.message || e); });
