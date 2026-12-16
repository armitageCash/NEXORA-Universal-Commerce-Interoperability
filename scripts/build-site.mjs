#!/usr/bin/env node
// Genera el sitio de GitHub Pages (docs/) y la vista por RFC (rfcs/*/README.md)
// a partir del documento fundacional: spec/NEXORA-Universal-Commerce-Interoperability.md
//
// Requisitos: Node >= 20 y pandoc >= 3 en el PATH. Sin dependencias npm.
// Uso:  node scripts/build-site.mjs          (o: make site)
//       node scripts/build-site.mjs --check  (falla si docs/ o rfcs/ no están al día)

import { readFileSync, writeFileSync, mkdirSync, rmSync, cpSync, existsSync, readdirSync, statSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { spawnSync } from 'node:child_process';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const SPEC = join(ROOT, 'spec', 'NEXORA-Universal-Commerce-Interoperability.md');
const SITE_SRC = join(ROOT, 'scripts', 'site');
const OUT_ROOT = process.env.NCP_SITE_OUT || ROOT;
const OUT = join(OUT_ROOT, 'docs');
const RFC_OUT = join(OUT_ROOT, 'rfcs');
const UPDATED = '2026-12-13';

// ───────────────────────── Modo --check (CI) ─────────────────────────
// Reconstruye en un directorio temporal y compara con lo versionado. Se comparan rfcs/ y los
// assets (incluido el índice de búsqueda) byte a byte; de docs/*.html solo se exige que existan
// las mismas páginas, para que el resultado no dependa de la versión exacta de pandoc.
if (process.argv.includes('--check')) {
  const tmp = mkdtempSync(join(tmpdir(), 'ncp-site-'));
  const r = spawnSync(process.execPath, [fileURLToPath(import.meta.url)], { env: { ...process.env, NCP_SITE_OUT: tmp }, stdio: 'inherit' });
  if (r.status !== 0) process.exit(r.status ?? 1);
  const list = (d) => (existsSync(d) ? readdirSync(d, { recursive: true }).map(String).filter(f => statSync(join(d, f)).isFile()).sort() : []);
  const problems = [];
  for (const base of ['rfcs', 'docs']) {
    const want = list(join(tmp, base)), have = list(join(ROOT, base));
    for (const f of want) if (!have.includes(f)) problems.push(`falta ${base}/${f}`);
    for (const f of have) if (!want.includes(f)) problems.push(`sobra ${base}/${f}`);
    for (const f of want) {
      const strict = base === 'rfcs' || f.startsWith('assets') || f === '.nojekyll';
      if (strict && have.includes(f) && !readFileSync(join(tmp, base, f)).equals(readFileSync(join(ROOT, base, f)))) problems.push(`desactualizado ${base}/${f}`);
    }
  }
  rmSync(tmp, { recursive: true, force: true });
  if (problems.length) { console.error('El sitio no está al día; ejecute `make site`:\n - ' + problems.join('\n - ')); process.exit(1); }
  console.log('docs/ y rfcs/ están al día.');
  process.exit(0);
}

// ───────────────────────── Catálogo de documentos ─────────────────────────
const DOCS = [
  { key: 'overview', group: 'rfc', num: 'NCP-0000', slug: 'overview', title: 'Visión, principios y arquitectura', cat: 'Informational',
    secs: ['1', '2', '3', '4', '5'], depends: [],
    summary: 'Qué es y qué no es NEXORA, principios fundacionales, decisiones confirmadas y arquitectura lógica.' },
  { key: 'core', group: 'rfc', num: 'NCP-0001', slug: 'core', title: 'Core Protocol', cat: 'Standards Track',
    secs: ['7', '8', '10', '21'], depends: [],
    summary: 'Identificadores, operaciones y semántica común, catálogo de capacidades y estándares reutilizados.' },
  { key: 'entity', group: 'rfc', num: 'NCP-0002', slug: 'entity-capability', title: 'Entity & Capability Model', cat: 'Standards Track',
    secs: ['6', '9'], depends: ['NCP-0001'],
    summary: 'Entidades, actores, capacidades, ofertas y perfiles comerciales.' },
  { key: 'manifest', group: 'rfc', num: 'NCP-0003', slug: 'manifest', title: 'Manifest Specification', cat: 'Standards Track',
    secs: ['11'], depends: ['NCP-0001', 'NCP-0002', 'NCP-0013'],
    summary: 'Declaración machine-readable de una entidad: formato JSON/YAML, estructura y reglas de publicación.' },
  { key: 'registry', group: 'rfc', num: 'NCP-0004', slug: 'registry', title: 'Registry & Federated Discovery', cat: 'Standards Track',
    secs: ['12', 'B'], depends: ['NCP-0003', 'NCP-0006', 'NCP-0013'],
    summary: 'Registros públicos y privados, modelo de datos, APIs, ciclo de vida, federación y enrutamiento.' },
  { key: 'lifecycle', group: 'rfc', num: 'NCP-0005', slug: 'commerce-lifecycle', title: 'Commerce Lifecycle', cat: 'Standards Track',
    secs: ['13'], depends: ['NCP-0001', 'NCP-0002'],
    summary: 'Estados universales, autoridad por tipo de hecho y operaciones de larga duración.' },
  { key: 'trust', group: 'rfc', num: 'NCP-0006', slug: 'trust-identity', title: 'Trust & Identity', cat: 'Standards Track',
    secs: ['14', '22'], depends: ['NCP-0001', 'NCP-0013'],
    summary: 'Niveles de confianza T0–T4, trust profile, autorización y modelo de amenazas.' },
  { key: 'payment', group: 'rfc', num: 'NCP-0007', slug: 'payment-interface', title: 'Payment Interface', cat: 'Standards Track',
    secs: ['15'], depends: ['NCP-0005'],
    summary: 'Contrato común con proveedores de pago: intención de pago, estados y reglas de seguridad.' },
  { key: 'bookable', group: 'rfc', num: 'NCP-0008', slug: 'bookable', title: 'Bookable Profile', cat: 'Standards Track',
    secs: ['16'], depends: ['NCP-0002', 'NCP-0005'],
    summary: 'Perfil para recursos que requieren disponibilidad, retención y reserva.' },
  { key: 'payable', group: 'rfc', num: 'NCP-0009', slug: 'payable', title: 'Payable Profile', cat: 'Standards Track',
    secs: ['17'], depends: ['NCP-0002', 'NCP-0005', 'NCP-0007'],
    summary: 'Perfil para bienes, servicios y obligaciones que se cotizan, ordenan o pagan.' },
  { key: 'mcp', group: 'rfc', num: 'NCP-0010', slug: 'mcp-binding', title: 'MCP Binding', cat: 'Standards Track',
    secs: ['18'], depends: ['NCP-0001', 'NCP-0006'],
    summary: 'Exposición de capacidades a agentes mediante MCP y niveles de riesgo R0–R4.' },
  { key: 'events', group: 'rfc', num: 'NCP-0011', slug: 'events', title: 'Events & Webhooks', cat: 'Standards Track',
    secs: ['19'], depends: ['NCP-0001', 'NCP-0013'],
    summary: 'Catálogo y envelope de eventos, entrega al menos una vez y orden por agregado.' },
  { key: 'xborder', group: 'rfc', num: 'NCP-0012', slug: 'cross-border', title: 'Cross-border Commerce', cat: 'Standards Track',
    secs: ['20'], depends: ['NCP-0001', 'NCP-0007'],
    summary: 'Datos transfronterizos y perfiles jurisdiccionales extensibles.' },
  { key: 'signatures', group: 'rfc', num: 'NCP-0013', slug: 'signatures', title: 'Signatures & Cryptographic Agility', cat: 'Standards Track',
    secs: ['A'], depends: ['NCP-0003', 'NCP-0006'],
    summary: 'Emisión y verificación de firmas sobre JSON/YAML con algoritmos clásicos, post-cuánticos e híbridos.' },
  { key: 'conformance', group: 'process', num: '', slug: 'conformance', title: 'Conformidad', cat: 'Proceso',
    secs: ['23'], depends: [], summary: 'Niveles y perfiles de conformidad y prueba fundamental de interoperabilidad.' },
  { key: 'governance', group: 'process', num: '', slug: 'governance', title: 'Gobernanza abierta', cat: 'Proceso',
    secs: ['24'], depends: [], summary: 'Estructura institucional propuesta, proceso abierto de RFC y licencias.' },
  { key: 'roadmap', group: 'process', num: '', slug: 'roadmap', title: 'Stack, hoja de ruta y estado', cat: 'Proceso',
    secs: ['25', '26', '27', '28', '29', '30', '31'], depends: [],
    summary: 'Stack de referencia, roadmap, criterios de salida de la 0.1.0, estructura del repositorio y pendientes.' },
];
for (const d of DOCS) d.file = d.group === 'rfc' ? `${d.num}-${d.slug}.html` : `${d.slug}.html`;
const byNum = Object.fromEntries(DOCS.filter(d => d.num).map(d => [d.num, d]));
const docOfSection = {};
for (const d of DOCS) for (const s of d.secs) docOfSection[s] = d;

// ───────────────────────── Utilidades ─────────────────────────
const esc = s => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const FENCE = /^\s*```/;
const HR = /^-{20,}\s*$/;

function pandoc(md) {
  const r = spawnSync('pandoc', ['-f', 'markdown', '-t', 'html5', '--wrap=none', '--no-highlight'],
    { input: md, encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
  if (r.error) throw new Error('No se pudo ejecutar pandoc: ' + r.error.message);
  if (r.status !== 0) throw new Error('pandoc falló: ' + r.stderr);
  return r.stdout;
}

// ───────────────────────── Lectura y partición del spec ─────────────────────────
const lines = readFileSync(SPEC, 'utf8').split('\n');
const preamble = [];
const chunks = [];              // { key, lines[] } en orden original
let cur = null, inFence = false, footer = [];
for (const line of lines) {
  if (FENCE.test(line)) inFence = !inFence;
  let m;
  if (!inFence && (m = line.match(/^## (\d+)\.\s/))) { cur = { key: m[1], lines: [] }; chunks.push(cur); }
  else if (!inFence && (m = line.match(/^## Anexo ([AB])\b/))) { cur = { key: m[1], lines: [] }; chunks.push(cur); }
  else if (!inFence && cur && cur.key === 'B' && HR.test(line)) { cur = null; footer.push(line); continue; }
  if (cur) cur.lines.push(line);
  else if (footer.length) footer.push(line);
  else preamble.push(line);
}
const chunkByKey = Object.fromEntries(chunks.map(c => [c.key, c]));
for (const d of DOCS) for (const s of d.secs) if (!chunkByKey[s]) throw new Error(`Sección ${s} no encontrada en el spec`);
for (const c of chunks) if (!docOfSection[c.key]) throw new Error(`Sección ${c.key} sin RFC asignada`);

// ───────────────────────── Identificadores de encabezados ─────────────────────────
function headingId(line) {
  let m;
  if ((m = line.match(/^## Anexo ([AB])\b/))) return `annex-${m[1].toLowerCase()}`;
  if ((m = line.match(/^#{3,5} ([AB])\.(\d+(?:\.\d+)*)\s/))) return `${m[1].toLowerCase()}-${m[2].replace(/\./g, '-')}`;
  if ((m = line.match(/^#{2,4} (\d+(?:\.\d+)*)\.?\s/))) return `s-${m[1].replace(/\./g, '-')}`;
  return null;
}
const idDoc = {};   // id -> doc
for (const c of chunks) {
  let f = false;
  for (const l of c.lines) {
    if (FENCE.test(l)) { f = !f; continue; }
    if (f || !l.startsWith('#')) continue;
    const id = headingId(l);
    if (id) idDoc[id] = docOfSection[c.key];
  }
}

// Anota encabezados con {#id} y enlaza referencias cruzadas.
function annotate(chunkLines, mode, currentDoc) {
  const href = id => {
    const d = idDoc[id];
    if (!d) return null;
    return mode === 'single' || d === currentDoc ? `#${id}` : `${d.file}#${id}`;
  };
  const link = (text, id) => { const h = href(id); return h ? `[${text}](${h})` : text; };
  const re = /(Anexo\s+([AB])(?:\.(\d+(?:\.\d+)*))?)|(\b([AB])\.(\d+(?:\.\d+)*)\b)|([Ss]ecci(?:ón|ones)\s+(\d+(?:\.\d+)*)(?:\s+y\s+(\d+(?:\.\d+)*))?)/g;
  const resolveSec = n => (idDoc[`s-${n.replace(/\./g, '-')}`] ? `s-${n.replace(/\./g, '-')}` : `s-${n.split('.')[0]}`);
  const xref = text => text.replace(re, (all, a, aL, aN, b, bL, bN, s, sN, sM) => {
    if (a) return link(all, aN ? `${aL.toLowerCase()}-${aN.replace(/\./g, '-')}` : `annex-${aL.toLowerCase()}`);
    if (b) return link(all, `${bL.toLowerCase()}-${bN.replace(/\./g, '-')}`);
    if (s) {
      const word = all.match(/^[Ss]ecci(?:ón|ones)/)[0];
      const first = link(`${word} ${sN}`, resolveSec(sN));
      return sM ? `${first} y ${link(sM, resolveSec(sM))}` : first;
    }
    return all;
  });
  let f = false;
  return chunkLines.map(l => {
    if (FENCE.test(l)) { f = !f; return l; }
    if (f) return l;
    if (l.startsWith('#')) {
      const id = headingId(l);
      return id ? `${l} {#${id}}` : l;
    }
    // no tocar código en línea
    return l.split('`').map((seg, i) => (i % 2 === 0 ? xref(seg) : seg)).join('`');
  });
}

// ───────────────────────── Render ─────────────────────────
const htmlOf = (md) => pandoc(md);
function tocOf(html) {
  const out = [];
  for (const m of html.matchAll(/<h([23]) id="([^"]+)">([\s\S]*?)<\/h\1>/g))
    out.push({ lvl: m[1], id: m[2], label: m[3].replace(/<[^>]+>/g, '').trim() });
  return out;
}
function plain(md) {
  return md.replace(/```[\s\S]*?```/g, ' ').replace(/`([^`]*)`/g, '$1').replace(/\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/\{#[^}]+\}/g, '').replace(/[|*_>#\\-]+/g, ' ').replace(/\s+/g, ' ').trim();
}
const searchIndex = [];
function indexChunk(doc, raw) {
  let title = null, id = null, buf = [], f = false;
  const flush = () => { if (title) searchIndex.push({ t: title, u: `${doc.file}#${id}`, d: `${doc.num || doc.title} · ${doc.title}`, x: plain(buf.join('\n')).slice(0, 1500) }); };
  for (const l of raw) {
    if (FENCE.test(l)) f = !f;
    if (!f && /^#{2,3} /.test(l)) {
      flush();
      title = l.replace(/^#+\s*/, '').replace(/`/g, '');
      id = headingId(l) || title.toLowerCase().replace(/[^a-z0-9]+/g, '-');
      buf = [];
    } else buf.push(l);
  }
  flush();
}

const navHtml = (current) => {
  const li = d => `<li><a href="${d.file}"${current === d.file ? ' aria-current="page"' : ''}>${d.num ? `<span>${d.num.replace('NCP-', '')}</span>` : ''}${esc(d.title)}</a></li>`;
  return `<a class="brand" href="index.html">NEXORA<small>Nexora Commerce Protocol · v0.1.0 draft</small></a>
<input id="q" type="search" placeholder="Buscar en la especificación…" aria-label="Buscar" autocomplete="off"><ul id="results"></ul>
<h4>Inicio</h4><ul><li><a href="index.html"${current === 'index.html' ? ' aria-current="page"' : ''}>Resumen</a></li><li><a href="spec.html"${current === 'spec.html' ? ' aria-current="page"' : ''}>Documento completo</a></li></ul>
<h4>RFC</h4><ul>${DOCS.filter(d => d.group === 'rfc').map(li).join('')}</ul>
<h4>Proceso</h4><ul>${DOCS.filter(d => d.group === 'process').map(li).join('')}</ul>`;
};

const page = ({ file, title, body, toc, desc }) => `<!doctype html>
<html lang="es">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${esc(title)} · NEXORA NCP</title>
<meta name="description" content="${esc(desc)}">
<link rel="stylesheet" href="assets/style.css">
</head>
<body>
<div class="layout">
<nav class="sidebar" aria-label="Navegación">${navHtml(file)}</nav>
<main id="top">${body}
<footer>NEXORA — Commerce without borders. Borrador experimental; no es un estándar ratificado. Actualizado ${UPDATED}. Generado desde <code>spec/</code>.</footer>
</main>
<aside class="toc" aria-label="En esta página">${toc.length ? '<h4>En esta página</h4><ul>' + toc.map(t => `<li class="l${t.lvl}"><a href="#${t.id}">${esc(t.label)}</a></li>`).join('') + '</ul>' : ''}</aside>
</div>
<script src="assets/app.js" defer></script>
</body>
</html>
`;

const pager = (d) => {
  const list = DOCS.filter(x => x.group === d.group);
  const i = list.indexOf(d);
  const a = list[i - 1], b = list[i + 1];
  return `<div class="pager"><span>${a ? `← <a href="${a.file}">${esc(a.num ? a.num + ' ' : '')}${esc(a.title)}</a>` : ''}</span><span>${b ? `<a href="${b.file}">${esc(b.num ? b.num + ' ' : '')}${esc(b.title)}</a> →` : ''}</span></div>`;
};

function metaBlock(d) {
  const dep = d.depends.length ? d.depends.map(n => `<a href="${byNum[n].file}">${n}</a>`).join(', ') : '—';
  const secs = d.secs.map(s => (s === 'A' || s === 'B' ? `Anexo ${s}` : `§${s}`)).join(', ');
  return `<div class="meta">
<div><b>Categoría</b>${esc(d.cat)}</div><div><b>Estado</b>Draft / Experimental</div>
<div><b>Versión</b>0.1.0</div><div><b>Actualizado</b>${UPDATED}</div>
<div><b>Depende de</b>${dep}</div><div><b>Origen</b>Documento fundacional: ${secs}</div></div>
<p class="notice">Borrador experimental. Las referencias «sección N» y «Anexo X» remiten al documento fundacional y enlazan a la RFC que contiene cada una.</p>`;
}

// Páginas por RFC / proceso
rmSync(OUT, { recursive: true, force: true });
mkdirSync(join(OUT, 'assets'), { recursive: true });
for (const d of DOCS) {
  const raw = d.secs.flatMap(s => chunkByKey[s].lines);
  const ann = annotate(raw, 'split', d).join('\n');
  const html = htmlOf(ann);
  const head = d.num
    ? `<span class="pill">${d.num}</span><h1 style="margin-top:.5rem">${esc(d.title)}</h1>`
    : `<span class="pill">${esc(d.cat)}</span><h1 style="margin-top:.5rem">${esc(d.title)}</h1>`;
  writeFileSync(join(OUT, d.file), page({ file: d.file, title: `${d.num ? d.num + ' ' : ''}${d.title}`, desc: d.summary,
    body: head + metaBlock(d) + html + pager(d), toc: tocOf(html) }));
  indexChunk(d, raw);
}

// Documento completo
{
  const all = chunks.flatMap(c => c.lines);
  const html = htmlOf(annotate(all, 'single', null).join('\n'));
  writeFileSync(join(OUT, 'spec.html'), page({ file: 'spec.html', title: 'Documento completo', desc: 'Documento fundacional NEXORA / NCP 0.1.0 completo',
    body: `<span class="pill">Documento fundacional</span><h1 style="margin-top:.5rem">NEXORA — Universal Commerce Interoperability</h1><p class="notice">Versión completa en una sola página. También disponible dividida en <a href="index.html">RFC</a>.</p>${html}`,
    toc: tocOf(html).filter(t => t.lvl === '2') }));
}

// Índice
{
  const pre = htmlOf(preamble.filter(l => !l.startsWith('# ') && !HR.test(l)).join('\n'));
  const row = d => `<tr><td>${d.num ? `<a href="${d.file}">${d.num}</a>` : '—'}</td><td><a href="${d.file}">${esc(d.title)}</a></td><td>${esc(d.cat)}</td><td>${esc(d.summary)}</td></tr>`;
  const table = (g) => `<table class="rfc-table"><thead><tr><th>RFC</th><th>Título</th><th>Categoría</th><th>Resumen</th></tr></thead><tbody>${DOCS.filter(d => d.group === g).map(row).join('')}</tbody></table>`;
  const body = `<div class="hero"><span class="pill">NCP 0.1.0 · Draft / Experimental</span>
<h1 style="font-size:2.6rem;margin-top:.6rem">NEXORA</h1>
<p class="lead">Infraestructura abierta de interoperabilidad comercial. Un protocolo, todos los negocios, todos los mercados.</p>
<div class="cta"><a class="btn primary" href="NCP-0000-overview.html">Empezar por la visión</a><a class="btn" href="spec.html">Documento completo</a></div></div>
<p class="notice">Este sitio presenta una especificación en borrador. <b>No es un estándar ratificado</b> ni está lista para producción (sección 31).</p>
<h2 id="rfcs" style="border-top:0">RFC</h2>${table('rfc')}
<h2 id="proceso">Documentos de proceso</h2>${table('process')}
<h2 id="resumen">Resumen del documento</h2>${pre}
<h2 id="estructura">Cómo está organizada</h2>
<p>El <a href="spec.html">documento fundacional</a> es la fuente. Este sitio y el directorio <code>rfcs/</code> del repositorio son vistas derivadas: cada RFC agrupa las secciones que le corresponden, con las referencias cruzadas enlazadas. El Anexo A es <a href="${byNum['NCP-0013'].file}">NCP-0013</a> (firmas) y el Anexo B forma parte de <a href="${byNum['NCP-0004'].file}">NCP-0004</a> (Registry).</p>`;
  writeFileSync(join(OUT, 'index.html'), page({ file: 'index.html', title: 'Inicio', desc: 'NEXORA — Universal Commerce Interoperability. Especificación NCP 0.1.0 en RFC.', body, toc: [] }));
}

writeFileSync(join(OUT, '404.html'), page({ file: '404.html', title: 'No encontrado', desc: 'Página no encontrada',
  body: '<h1>404</h1><p>No existe esa página. <a href="index.html">Volver al inicio</a>.</p>', toc: [] }));
writeFileSync(join(OUT, 'assets', 'search-index.json'), JSON.stringify(searchIndex));
cpSync(join(SITE_SRC, 'style.css'), join(OUT, 'assets', 'style.css'));
cpSync(join(SITE_SRC, 'app.js'), join(OUT, 'assets', 'app.js'));
writeFileSync(join(OUT, '.nojekyll'), '');

// ───────────────────────── rfcs/*/README.md (vista derivada) ─────────────────────────
for (const d of DOCS.filter(x => x.group === 'rfc')) {
  const dir = join(RFC_OUT, `${d.num}-${d.slug}`);
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(dir, { recursive: true });
  const raw = d.secs.flatMap(s => chunkByKey[s].lines).join('\n').trimEnd();
  const dep = d.depends.length ? d.depends.join(', ') : '—';
  const secs = d.secs.map(s => (s === 'A' || s === 'B' ? `Anexo ${s}` : `§${s}`)).join(', ');
  writeFileSync(join(dir, 'README.md'),
`<!-- GENERADO por scripts/build-site.mjs desde spec/. No editar: edite el documento fundacional. -->

# ${d.num} — ${d.title}

| | |
|---|---|
| **Categoría** | ${d.cat} |
| **Estado** | Draft / Experimental |
| **Versión** | 0.1.0 |
| **Actualizado** | ${UPDATED} |
| **Depende de** | ${dep} |
| **Origen** | Documento fundacional: ${secs} |

> Borrador experimental. Las referencias «sección N» y «Anexo X» remiten al documento fundacional (\`spec/\`).

${raw}
`);
}
writeFileSync(join(RFC_OUT, 'README.md'),
`<!-- GENERADO por scripts/build-site.mjs -->
# RFC de NEXORA (NCP)

Vista derivada del documento fundacional \`spec/NEXORA-Universal-Commerce-Interoperability.md\`.

| RFC | Título | Categoría |
|---|---|---|
${DOCS.filter(d => d.group === 'rfc').map(d => `| [${d.num}](${d.num}-${d.slug}/README.md) | ${d.title} | ${d.cat} |`).join('\n')}

Cuando una RFC se ratifique, su carpeta pasa a ser la fuente y se retira del documento fundacional.
`);

console.log(`Sitio generado: ${DOCS.length} páginas + spec.html + índice (${searchIndex.length} entradas de búsqueda).`);
