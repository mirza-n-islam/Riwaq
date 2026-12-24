/* Connects the interface to the phone: saved settings, real dates, own pictures, the wallpaper and the home screen widget. */
'use strict';
(async () => {
  const KEEP = ['theme', 'cu', 'accent', 'corners', 'density', 'heads', 'body', 'fav', 'on', 'target', 't', 'adj', 'mood', 'hue', 'vi', 'vk', 'tl', 'mine', 'note', 'dk', 'wg', 'wz', 'cols', 'city'];
  const base = 'https://riwaq.local/lib/';
  const own = o => ({ id: o.id, title: o.title, cat: 'Your wallpapers', by: 'You', res: o.width + ' × ' + o.height, tags: 'yours', desc: 'A picture you added. It stays on this phone.', t: base + o.id + '-t.jpg', f: base + o.id + '-p.jpg', p: base + o.id + '-p.jpg', co: {}, pal: [160, 40, 38, 40], own: true });
  const b = JSON.parse(Phone.boot());
  let app = null, last = '', look = null, timer = 0, page = '';
  const place = s => CITIES.find(c => c[0] === s.city) || CITIES[0];
  const wish = s => {
    const v = vlist(s), c = place(s), q = v[s.vi % v.length], favs = W.filter(x => s.fav[x.id]).map(x => x.id);
    return { on: !!s.t.widgets, kinds: Object.keys(s.wg).filter(k => s.wg[k]), size: s.wz, verse: { k: q.k, ar: q.ar, en: q.en, ref: q.ref }, translation: true, note: s.note, dhikr: s.dk, adjust: s.adj, city: c[0], lat: c[1], lon: c[2], daily: s.t.daily ? favs : [] };
  };

  window.RIWAQ_HOST = {
    base: 'https://riwaq.local/', ui: b.ui, placed: b.placed, facts: null,
    refresh() {
      Promise.resolve().then(() => { this.read(); app && app.setState({}); });
    },
    read() {
      const s = app ? app.state : b.ui || {}, c = place(s);
      this.facts = JSON.parse(Phone.facts(s.adj || 0, c[1], c[2]));
    },
    resume() {
      if (!app) return;
      this.placed = Phone.placed();
      // the widget counts dhikr on its own while the app is closed
      const saved = JSON.parse(Phone.boot()).ui;
      this.read();
      app.setState(saved ? { dk: saved.dk } : {});
    },
    apply: (x, target, pan, done) => Phone.apply(x.id, target, pan, done),
    pin: () => Phone.pin(),
    removeOwn: id => Phone.removeOwn(id),
    added(o) { const x = own(o); W.unshift(x); app.setState({ page: 'preview', from: 'wallpapers', cat: 'Your wallpapers', q: '', id: x.id, sheet: false }); app.say(x.title + ' is added'); },
    /* called after every change on the page */
    sync(c) {
      app = c;
      if (page !== c.state.page) { page = c.state.page; const e = document.querySelector('.scr'); if (e) e.scrollTop = 0; }
      const s = c.state, dark = s.page === 'preview' || s.page === 'mood' || luma(getComputedStyle(document.querySelector('.rq')).getPropertyValue('--bg')) < .5;
      if (dark !== look) { look = dark; Phone.look(dark); }
      const now = JSON.stringify([Object.fromEntries(KEEP.map(k => [k, s[k]])), wish(s)]);
      if (now === last) return;
      const first = !last;
      last = now;
      if (first && b.ui) return;
      clearTimeout(timer);
      timer = setTimeout(() => { const [ui, w] = JSON.parse(now); Phone.save(JSON.stringify(ui), JSON.stringify(w)); }, 200);
    },
  };
  const luma = h => { const n = parseInt(h.trim().slice(1), 16); return ((n >> 16) * .299 + (n >> 8 & 255) * .587 + (n & 255) * .114) / 255; };
  window.RIWAQ_BARS = (top, bottom, keys) => { const r = document.documentElement.style; r.setProperty('--bar-top', top + 'px'); r.setProperty('--bar-bottom', bottom + 'px'); r.setProperty('--keys', keys + 'px'); };

  const script = u => new Promise((ok, no) => { const e = document.createElement('script'); e.src = u; e.onload = ok; e.onerror = no; document.body.append(e); });
  await script('runtime.js');
  await script('app.js');
  W.forEach(x => { x.t = base + x.id + '-t.jpg'; x.f = x.p = base + x.id + '-p.jpg'; x.res = '1080 × 1920'; });
  W.unshift(...b.own.map(own));
  window.RIWAQ_HOST.read();
  start();
  setInterval(() => { if (!document.hidden && app.state.page === 'widgets') app.setState({}); }, 20000);
  setInterval(() => window.RIWAQ_HOST.refresh(), 600000);
})().catch(e => { document.getElementById('root').textContent = 'Riwaq could not start. ' + (e && e.message || e); });
