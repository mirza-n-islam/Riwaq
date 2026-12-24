/* Connects the interface to the program behind it: saved settings, real dates, own pictures and the wallpaper service. */
'use strict';
(async () => {
  const call = (name, args, opt) => window.__TAURI_INTERNALS__.invoke(name, args, opt);
  const KEEP = ['theme', 'cu', 'accent', 'mode', 'sidebar', 'corners', 'density', 'heads', 'body', 'look', 'fav', 'on', 'fit', 't', 'adj', 'mood', 'hue', 'vi', 'vk', 'tl', 'mine', 'note', 'dk', 'wg', 'cols', 'slots', 'city', 'rot', 'rh', 'applied', 'view', 'sort', 'd1', 'd2'];
  const base = navigator.userAgent.includes('Windows') ? 'http://riwaq.localhost/' : 'riwaq://localhost/';
  const own = o => ({ id: o.id, title: o.title, cat: 'Your wallpapers', by: 'You', res: o.width + ' × ' + o.height, ratio: Math.abs(o.width / o.height - 16 / 9) < .02 ? '16:9' : o.width / o.height > 2 ? '21:9' : 'Other', size: (o.bytes / 1e6).toFixed(1) + ' MB', kind: '', tags: 'yours', desc: 'A picture you added.', t: base + 'own/' + o.id + '-t.jpg', f: base + 'own/' + o.id + '-f.jpg', co: {}, pal: [160, 40, 38, 40], own: true });
  const b = await call('boot');
  let app = null, uiTimer = 0, applyTimer = 0, lastUi = '', lastWish = '', boot = b.autostart;

  const hourly = (s, h) => s.rot[((h - (s.rh || 0)) % 24 + 24) % 24 % s.rot.length];
  const day = s => { let from = 0; return s.slots.map(([id, w]) => { const r = [from * 60, id]; from += w; return r; }); };
  const slots = s => s.t.day ? day(s) : s.rot && s.rot.length ? Array.from({ length: 24 }, (_, h) => [h * 60, hourly(s, h)]) : [];
  const place = s => CITIES.find(c => c[0] === s.city) || CITIES[0];

  const wish = s => {
    const v = vlist(s), c = place(s);
    return {
      running: !!s.t.svc, displays: { 1: s.on[1], 2: s.on[2] }, mirror: !!s.t.mirror, fit: s.fit, widgets_on: !!s.t.widgets, translation: !!s.t.vtr, bangla: s.tl === 'bn',
      widgets: Object.entries(s.wg).filter(([, z]) => z.on).map(([kind, z]) => ({ kind, place: z.p, size: z.sz, panel: z.st === 'panel' })),
      verse: { mood: s.mood, reference: v[s.vi % v.length].ref }, note: s.note, dhikr: s.dk, hijri_adjust: s.adj,
      city: { name: c[0], lat: c[1], lon: c[2] }, slots: slots(s),
    };
  };

  window.RIWAQ_HOST = {
    base, ui: b.ui, displays: b.displays.length ? b.displays : [{ width: 1920, height: 1080 }], usage: { cpu: '', mem: 'Starting' }, facts: null,
    current(s) { const l = slots(s); if (!l.length) return s.on[1]; const n = new Date(), m = n.getHours() * 60 + n.getMinutes(); return (l.filter(x => x[0] <= m).pop() || l[l.length - 1])[1]; },
    async refresh() {
      await Promise.resolve();
      const s = app ? app.state : { adj: b.ui?.adj || 0, city: b.ui?.city };
      const c = place(s);
      this.facts = await call('today', { adjust: s.adj, lat: c[1], lon: c[2] });
      if (app) app.setState({});
    },
    async addOwn(file, title) { return own(await call('add_own', await file.arrayBuffer(), { headers: { 'x-title': encodeURIComponent(title) } })); },
    removeOwn: id => call('remove_own', { id, removed: true }),
    restoreOwn: id => call('remove_own', { id, removed: false }),
    exportTheme: theme => call('export_theme', { theme }),
    /* called after every change on the page */
    sync(c) {
      app = c;
      const s = c.state;
      if (!!s.t.boot !== boot) { boot = !!s.t.boot; call('autostart', { on: boot }).catch(e => { boot = !boot; c.setState({ t: { ...c.state.t, boot: boot ? 1 : 0 } }); c.say('This could not be changed. ' + e); }); }
      const ui = JSON.stringify(Object.fromEntries(KEEP.map(k => [k, s[k]])));
      if (ui !== lastUi) { lastUi = ui; clearTimeout(uiTimer); uiTimer = setTimeout(() => call('save_ui', { ui: JSON.parse(ui) }).catch(e => c.say('Your settings could not be saved. ' + e)), 300); }
      // nothing on the desktop changes until a wallpaper is applied or widgets are turned on
      if (!s.applied && !s.t.widgets) return;
      if (!s.applied) return c.setState({ applied: 1 });
      const w = JSON.stringify(wish(s));
      if (w !== lastWish) { const first = !lastWish && b.ui; lastWish = w; if (first) return; clearTimeout(applyTimer); applyTimer = setTimeout(() => call('apply', { wish: JSON.parse(w) }).catch(e => c.say('The wallpaper could not be changed. ' + e)), 120); }
    },
  };

  const script = u => new Promise((ok, no) => { const e = document.createElement('script'); e.src = u; e.onload = ok; e.onerror = no; document.body.append(e); });
  await script('runtime.js');
  await script('app.js');
  W.forEach(x => { x.kind = ''; for (const k of ['t', 'f']) x[k] = base + 'lib/' + x[k].slice(6); });
  W.unshift(...b.own.map(own));
  await window.RIWAQ_HOST.refresh();
  if (!b.ui) window.RIWAQ_HOST.ui = { t: { boot: b.autostart ? 1 : 0 } };
  else window.RIWAQ_HOST.ui.t = { ...b.ui.t, boot: b.autostart ? 1 : 0 };
  start();

  let error = null;
  setInterval(async () => {
    const page = app.state.page;
    if (document.hidden || (page !== 'display' && Date.now() % 30000 > 3000)) return;
    const u = await call('usage');
    window.RIWAQ_HOST.usage = u.alive ? { cpu: u.cpu < .1 ? 'Under 0.1%' : u.cpu.toFixed(1) + '%', mem: (u.memory / 1e6).toFixed(0) + ' MB' } : { cpu: 'Not running', mem: 'Not running' };
    if (u.error && u.error !== error) app.say('The wallpaper could not be shown. ' + u.error);
    error = u.error;
    if (page === 'display') app.setState({});
  }, 2000);
  setInterval(() => window.RIWAQ_HOST.refresh(), 600000);
})().catch(e => { document.getElementById('root').textContent = 'Riwaq could not start. ' + (e && e.message || e); });
