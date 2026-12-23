/* A very small view layer. It fills index.html's template with values and changes only what differs on the page. */
'use strict';
const ROOT = document.getElementById('root');
const SVG = 'http://www.w3.org/2000/svg';
let TPL = null;

const get = (path, ctx) => path === 'true' ? true : path === 'false' ? false : path.split('.').reduce((a, k) => a == null ? undefined : a[k], ctx);
const val = (s, ctx) => {
  const m = s.match(/^\{\{([^}]+)\}\}$/);
  return m ? get(m[1], ctx) : s.replace(/\{\{([^}]+)\}\}/g, (_, p) => get(p, ctx) ?? '');
};
const src = u => typeof u === 'string' && u.startsWith('./img/') ? HOST.base + 'lib/' + u.slice(6) : u;

/* template + values -> plain description of the page */
function build(node, ctx, out) {
  if (node.nodeType === 3) {
    const t = String(val(node.data, ctx) ?? '');
    const last = out[out.length - 1];
    if (last && last.text !== undefined) last.text += t; else out.push({ text: t });
    return;
  }
  if (node.nodeType !== 1) return;
  const name = node.localName;
  if (name === 'sc-for') {
    const list = val(node.getAttribute('list'), ctx), as = node.getAttribute('as');
    for (const x of Array.isArray(list) ? list : []) { const c = { ...ctx, [as]: x }; node.childNodes.forEach(k => build(k, c, out)); }
    return;
  }
  if (name === 'sc-if') {
    if (val(node.getAttribute('value'), ctx)) node.childNodes.forEach(k => build(k, ctx, out));
    return;
  }
  const v = { tag: name.replace(/^x-(select|option)$/, '$1'), svg: node.namespaceURI === SVG, name: node.tagName, at: {}, on: {}, kids: [] };
  for (const a of node.attributes) {
    const x = val(a.value, ctx), k = a.name;
    if (k.startsWith('hint-')) continue;
    if (k.startsWith('on')) { if (typeof x === 'function') v.on[k === 'onchange' ? 'input' : k.slice(2)] = x; }
    else if (k === 'style' && x && typeof x === 'object') v.vars = x;
    else if (k === 'disabled') v.disabled = !!x;
    else if (k === 'value') v.value = x ?? '';
    else if (x !== undefined && x !== null) v.at[k] = k === 'src' ? src(x) : String(x);
  }
  node.childNodes.forEach(k => build(k, ctx, v.kids));
  out.push(v);
}

const fire = e => { const f = e.currentTarget.__on?.[e.type]; if (f) f(e); };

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
  for (const k in v.on) if (!e.__on || !(k in e.__on)) e.addEventListener(k, fire);
  e.__on = v.on;
  if (v.disabled !== undefined) e.disabled = v.disabled;
  children(e, v.kids);
  if (v.value !== undefined && String(e.value) !== String(v.value)) e.value = v.value;
}
function same(n, v) {
  return v.text !== undefined ? n.nodeType === 3 : n.nodeType === 1 && (v.svg ? n.tagName === v.name : n.localName === v.tag) && (n.__at?.type || '') === (v.at.type || '') && (n.__at?.class?.split(' ')[0] || '') === (v.at.class?.split(' ')[0] || '');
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
    TPL.childNodes.forEach(n => build(n, v, out));
    children(ROOT, out);
    HOST.sync(this);
  }
}
function start() {
  TPL = document.getElementById('view').content;
  const app = window.RIWAQ = new Component({});
  app.draw();
  app.componentDidMount?.();
}
