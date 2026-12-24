/* A very small view layer. It fills index.html's template with values and changes only what differs on the page.
   The template is read once, and one listener per kind of event serves the whole page. */
'use strict';
const ROOT = document.getElementById('root');
const SVG = 'http://www.w3.org/2000/svg';
let TPL = null;

const src = u => typeof u === 'string' && u.startsWith('./img/') ? HOST.base + 'lib/' + u.slice(6) : u;

/* "{{a.b}}" -> a function that finds the value. Plain text stays text. */
const path = p => {
  if (p === 'true' || p === 'false') return () => p === 'true';
  const k = p.split('.');
  return k.length === 1 ? c => c[k[0]] : c => { let a = c; for (const x of k) { if (a == null) return undefined; a = a[x]; } return a; };
};
const value = s => {
  const m = s.match(/^\{\{([^}]+)\}\}$/);
  if (m) return path(m[1]);
  if (!s.includes('{{')) return () => s;
  const parts = s.split(/\{\{([^}]+)\}\}/).map((x, i) => i % 2 ? path(x) : x);
  return c => { let r = ''; for (const x of parts) r += typeof x === 'string' ? x : x(c) ?? ''; return r; };
};

/* template -> a function that adds this part of the page, as a plain description, to a list */
function compile(node) {
  if (node.nodeType === 3) {
    const f = value(node.data);
    return (c, out) => {
      const t = String(f(c) ?? ''), last = out[out.length - 1];
      if (last && last.text !== undefined) last.text += t; else out.push({ text: t });
    };
  }
  if (node.nodeType !== 1) return null;
  const name = node.localName, kids = [...node.childNodes].map(compile).filter(Boolean);
  const all = (c, out) => { for (const k of kids) k(c, out); };
  if (name === 'sc-for') {
    const list = value(node.getAttribute('list')), as = node.getAttribute('as');
    return (c, out) => { const l = list(c); if (Array.isArray(l)) for (const x of l) { const d = Object.create(c); d[as] = x; all(d, out); } };
  }
  if (name === 'sc-if') {
    const test = value(node.getAttribute('value'));
    return (c, out) => { if (test(c)) all(c, out); };
  }
  const tag = name.replace(/^x-(select|option)$/, '$1'), svg = node.namespaceURI === SVG, own = node.tagName;
  const at = [], on = [];
  let style = null, disabled = null, val = null;
  for (const a of node.attributes) {
    const k = a.name, f = value(a.value);
    if (k.startsWith('hint-')) continue;
    if (k.startsWith('on')) on.push([k === 'onchange' ? 'input' : k.slice(2), f]);
    else if (k === 'disabled') disabled = f;
    else if (k === 'value') val = f;
    else if (k === 'style') style = f;
    else at.push([k, f]);
  }
  return (c, out) => {
    const v = { tag, svg, name: own, at: {}, on: null, kids: [] };
    for (const [k, f] of at) { const x = f(c); if (x !== undefined && x !== null) v.at[k] = k === 'src' ? src(x) : String(x); }
    if (style) { const x = style(c); if (x && typeof x === 'object') v.vars = x; else if (x) v.at.style = x; }
    for (const [k, f] of on) { const x = f(c); if (typeof x === 'function') (v.on = v.on || {})[k] = x; }
    if (disabled) v.disabled = !!disabled(c);
    if (val) v.value = val(c) ?? '';
    all(c, v.kids);
    out.push(v);
  };
}

/* Events are caught once, at the top, and given to the nearest part of the page that asked for them. */
const heard = new Set();
const listen = type => {
  if (heard.has(type)) return;
  heard.add(type);
  // leaving is not passed upwards by the browser, so it is caught on the way down
  const direct = type === 'pointerleave' || type === 'dragleave' || type === 'scroll';
  ROOT.addEventListener(type, e => {
    for (let n = e.target; n && n !== ROOT; n = n.parentNode) {
      const f = n.__on && n.__on[type];
      if (f) { if (!n.disabled) f(e); return; }
      if (direct) return;
    }
  }, direct);
};

function make(v) {
  if (v.text !== undefined) return document.createTextNode(v.text);
  const e = v.svg ? document.createElementNS(SVG, v.name) : document.createElement(v.tag);
  sync(e, v);
  return e;
}
function sync(e, v) {
  const old = e.__at || {};
  for (const k in old) if (!(k in v.at)) e.removeAttribute(k);
  for (const k in v.at) if (old[k] !== v.at[k]) e.setAttribute(k, v.at[k]);
  e.__at = v.at;
  if (v.vars) {
    const was = e.__vars || {};
    for (const k in v.vars) if (was[k] !== v.vars[k]) k.startsWith('--') ? e.style.setProperty(k, v.vars[k]) : e.style[k] = v.vars[k];
    e.__vars = v.vars;
  }
  if (v.on) for (const k in v.on) listen(k);
  e.__on = v.on;
  if (v.disabled !== undefined && e.disabled !== v.disabled) e.disabled = v.disabled;
  children(e, v.kids);
  if (v.value !== undefined && String(e.value) !== String(v.value)) e.value = v.value;
}
const first = c => { const i = c ? c.indexOf(' ') : -1; return i < 0 ? c || '' : c.slice(0, i); };
function same(n, v) {
  if (v.text !== undefined) return n.nodeType === 3;
  if (n.nodeType !== 1 || (v.svg ? n.tagName !== v.name : n.localName !== v.tag)) return false;
  const a = n.__at || {};
  return (a.type || '') === (v.at.type || '') && first(a.class) === first(v.at.class);
}
function children(e, kids) {
  let n = e.firstChild;
  for (const v of kids) {
    if (n && same(n, v)) {
      if (v.text !== undefined) { if (n.data !== v.text) n.data = v.text; } else sync(n, v);
      n = n.nextSibling;
    } else {
      const m = make(v);
      if (n) { const next = n.nextSibling; e.replaceChild(m, n); n = next; } else e.appendChild(m);
    }
  }
  while (n) { const next = n.nextSibling; e.removeChild(n); n = next; }
}

class DCLogic {
  constructor(props) { this.props = props; }
  setState(o) {
    Object.assign(this.state, typeof o === 'function' ? o(this.state) : o);
    if (!this.due) this.due = requestAnimationFrame(() => { this.due = 0; this.draw(); });
  }
  draw() {
    const out = [], v = this.renderVals();
    for (const f of TPL) f(v, out);
    children(ROOT, out);
    HOST.sync(this);
  }
}
function start() {
  TPL = [...document.getElementById('view').content.childNodes].map(compile).filter(Boolean);
  const app = window.RIWAQ = new Component({});
  app.draw();
  app.componentDidMount?.();
}
