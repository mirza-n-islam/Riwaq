/* Connects the interface to the phone: saved settings, real dates, own pictures, the wallpaper and the home screen widget. */
'use strict';
(async () => {
  const KEEP = ['theme', 'cu', 'accent', 'icon', 'shape', 'corners', 'density', 'heads', 'body', 'fav', 'rfav', 'on', 'target', 't', 'adj', 'mood', 'mood2', 'air', 'hue', 'tu', 'tf', 'vi', 've', 'pin', 'vk', 'tl', 'mine', 'note', 'dk', 'dn', 'dq', 'dw', 'wg', 'wz', 'wop', 'cols', 'city', 'way', 'src', 'every', 'step', 'seed', 'mom', 'days', 'visit', 'dt', 'v12', 'setup', 'taste', 'wq', 'tz', 'pa', 'fa', 'fb', 'fw', 'wtr', 'ramNo', 'pn'];
  const base = 'https://riwaq.local/lib/';
  const own = o => ({ id: o.id, title: o.title, cat: 'Your wallpapers', by: 'You', res: o.width + ' × ' + o.height, tags: 'yours', desc: 'A picture you added. It stays on this phone.', t: base + o.id + '-t.jpg', f: base + o.id + '-p.jpg', p: base + o.id + '-p.jpg', co: {}, cs: [], pal: [160, 40, 38, 40], own: true });
  const b = JSON.parse(Phone.boot());
  let app = null, last = '', look = null, timer = 0, page = '', icon = b.ui && b.ui.icon || 1;
  const place = s => CITIES.find(c => c[0] === s.city) || CITIES[0];
  const words = v => ({ k: v.k, ar: v.ar, en: v.en, ref: v.ref, lab: v.lab || v.ref });
  /* the texts of the mood when they take turns. The first one is due when the clock's count of turns can be divided by their number */
  const turns = (s, v) => s.ve && !s.pin && v.length > 1 ? v.map((_, i) => v[((i + s.vi) % v.length + v.length) % v.length]) : [];
  /* everything the phone needs to know, in its own words. See Wish in Store.kt */
  const wish = s => {
    const v = vlist(s), c = place(s), big = !!s.t.big;
    // on a phone the texts of the calendar are short ones too, as far as there are any
    const short = l => { const q = l.map(x => say(x, s)), f = q.filter(brief); return (f.length ? f : q).map(words); };
    return {
      on: !!s.t.widgets, kinds: Object.keys(s.wg).filter(k => s.wg[k]), size: big ? 3 : s.wz, back: big ? Math.max(85, s.wop) : s.wop, fades: big ? {} : s.wtr || {}, zone: s.tz, allPrayers: s.pa === 'all', ramadanMode: !!s.t.ram, arabicFont: s.fa, banglaFont: s.fb, font: s.fw, verse: words(v[vidx(s, v.length)]), texts: turns(s, v).map(words), textEvery: s.ve, translation: true, note: s.note, dhikr: s.dk, dhikrWord: s.dn, dhikrTurns: dhOn(s), dhikrWords: Object.keys(s.dw).filter(k => s.dw[k]), adjust: s.adj, city: c[0], lat: c[1], lon: c[2], fahrenheit: s.tu === 'f', hour12: s.tf === '12',
      target: s.target, every: s.way === 'list' ? s.every : 0, turns: s.way === 'list' ? playIds(s) : [],
      moments: s.way === 'day' ? Object.fromEntries(Object.keys(PTN).map(k => [k, momIds(s, k)])) : {},
      seasons: seasonsOf(s),
      dayTexts: s.t.cal || s.t.ram ? Object.fromEntries(Object.entries(CD).map(([k, l]) => [k, short(l)])) : {},
    };
  };

  window.RIWAQ_HOST = {
    base: 'https://riwaq.local/', ui: b.ui, placed: b.placed, canSave: b.canSave, version: b.version, h12: b.h12, tall: b.tall, facts: null, sky: b.sky,
    /* the phone calls this when it has new weather, or could not get any */
    weather(w) { this.sky = w; if (app) app.setState({}); },
    refresh() {
      Promise.resolve().then(() => { this.read(); app && app.setState({}); });
    },
    read() {
      const s = app ? app.state : b.ui || {}, c = place(s);
      this.facts = JSON.parse(Phone.facts(s.adj || 0, c[1], c[2], s.tz || ''));
    },
    resume() {
      if (!app) return;
      this.placed = Phone.placed();
      // the widget counts dhikr on its own while the app is closed
      const saved = JSON.parse(Phone.boot()).ui;
      this.read();
      Phone.sky();
      app.setState(saved && saved.dn ? { dk: saved.dk, dn: saved.dn } : {});
    },
    apply: (x, target, pan, done) => Phone.apply(x.id, target, pan, done),
    download: (x, v) => Phone.download(x.id, x.title, v ? JSON.stringify(words(v)) : ''),
    addPhoto: (jpeg, title) => Phone.addPhoto(jpeg, title),
    copy: m => Phone.copy(m),
    link: u => Phone.link(u),
    pin: () => Phone.pin(),
    removeOwn: id => Phone.removeOwn(id),
    added(o) { const x = own(o); W.unshift(x); app.setState({ page: 'preview', from: 'wallpapers', cat: 'Your wallpapers', grp: '', q: '', id: x.id, sheet: '', ed: null }); app.say(x.title + ' is added'); },
    /* called after every change on the page */
    sync(c) {
      app = c;
      const at = c.state.page + c.state.grp;
      if (page !== at) { page = at; const e = document.querySelector('.scr'); if (e) e.scrollTop = 0; }
      const s = c.state, dark = ['preview', 'mood', 'setup', 'edit'].includes(s.page) || luma(getComputedStyle(document.querySelector('.rq')).getPropertyValue('--bg')) < .5;
      if (dark !== look) { look = dark; Phone.look(dark); }
      if (s.icon !== icon) { icon = s.icon; Phone.icon(icon); }
      const now = JSON.stringify([Object.fromEntries(KEEP.map(k => [k, s[k]])), wish(s)]);
      if (now === last) return;
      last = now;
      clearTimeout(timer);
      timer = setTimeout(() => { const [ui, w] = JSON.parse(now); Phone.save(JSON.stringify(ui), JSON.stringify(w)); }, 200);
    },
  };
  const luma = h => { const n = parseInt(h.trim().slice(1), 16); return ((n >> 16) * .299 + (n >> 8 & 255) * .587 + (n & 255) * .114) / 255; };
  window.RIWAQ_BARS = (top, bottom, keys) => { const r = document.documentElement.style; r.setProperty('--bar-top', top + 'px'); r.setProperty('--bar-bottom', bottom + 'px'); r.setProperty('--keys', keys + 'px'); };

  const script = u => new Promise((ok, no) => { const e = document.createElement('script'); e.src = u; e.async = false; e.onload = ok; e.onerror = no; document.body.append(e); });
  await Promise.all(['runtime.js', ...document.body.dataset.modules.split(' ')].map(script));
  W.forEach(x => { x.t = base + x.id + '-t.jpg'; x.f = x.p = base + x.id + '-p.jpg'; });
  W.unshift(...b.own.map(own));
  window.RIWAQ_HOST.read();
  start();
  Phone.sky();
  setInterval(() => { if (!document.hidden && ['widgets', 'way', 'setup'].includes(app.state.page)) app.setState({}); }, 20000);
  setInterval(() => { window.RIWAQ_HOST.refresh(); if (!document.hidden) Phone.sky(); }, 600000);
})().catch(e => { document.getElementById('root').textContent = 'Riwaq could not start. ' + (e && e.message || e); });
