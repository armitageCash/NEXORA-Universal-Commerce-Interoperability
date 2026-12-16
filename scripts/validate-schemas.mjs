#!/usr/bin/env node
// Valida los JSON Schemas de /schemas, los ejemplos de /examples y casos negativos conocidos.
import Ajv2020 from 'ajv/dist/2020.js'
import addFormats from 'ajv-formats'
import { readFileSync, readdirSync, statSync } from 'node:fs'
import { join, dirname } from 'node:path'
import { fileURLToPath } from 'node:url'

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..')
const ajv = new Ajv2020({ strict: true, allErrors: true })
addFormats(ajv)

const read = (p) => JSON.parse(readFileSync(join(ROOT, p), 'utf8'))
const walk = (d) => readdirSync(d).flatMap((n) => {
  const p = join(d, n)
  return statSync(p).isDirectory() ? walk(p) : p.endsWith('.schema.json') ? [p] : []
})

const schemas = walk(join(ROOT, 'schemas'))
for (const f of schemas) ajv.addSchema(JSON.parse(readFileSync(f, 'utf8')))
const B = 'https://nexora.example/schemas'
const get = (id) => ajv.getSchema(`${B}/${id}`) ?? (() => { throw new Error(`esquema no encontrado: ${id}`) })()

let failures = 0
const check = (name, ok) => { console.log(`${ok ? '  ok ' : ' FAIL'}  ${name}`); if (!ok) failures++ }

console.log(`${schemas.length} esquemas compilados`)

// Ejemplos válidos
const positives = [
  ['examples/manifests/hotel-caribe.manifest.json', 'manifest/manifest.schema.json'],
  ['examples/manifests/hotel-caribe.keys.json', 'manifest/keyset.schema.json'],
  ['examples/registry/registry-info.json', 'registry/registry-info.schema.json'],
  ['examples/beauty-store-spa/public/.well-known/ncp/manifest.json', 'manifest/manifest.schema.json'],
]
for (const [file, schema] of positives) {
  const v = get(schema)
  check(`${file} cumple ${schema}`, v(read(file)) === true || (console.log(v.errors), false))
}
const entry = get('registry/change-entry.schema.json')
for (const e of read('examples/registry/change-feed.json')) check(`change-feed seq ${e.seq}`, entry(e) === true || (console.log(entry.errors), false))

// Casos negativos
const m = () => structuredClone(read('examples/manifests/hotel-caribe.manifest.json'))
const manifest = get('manifest/manifest.schema.json')
const negatives = {
  'modo "any" no existe': (x) => { x.trust.signature_policy.mode = 'any' },
  'sin firmas': (x) => { x.signatures = [] },
  'más de 8 firmas': (x) => { x.signatures = Array(9).fill(x.signatures[0]) },
  'identificador en mayúsculas': (x) => { x.identity.id = 'ncp:entity:co:business:Hotel' },
  'sequence 0': (x) => { x.manifest.sequence = 0 },
  'sequence no entero seguro': (x) => { x.manifest.sequence = 9007199254740992 },
  'keyset_uri sin https': (x) => { x.trust.signature_policy.keyset_uri = 'http://x.example/keys.json' },
  'entrada de firma con header sin proteger': (x) => { x.signatures[0].header = { alg: 'none' } },
  'firma con caracteres fuera de base64url': (x) => { x.signatures[0].signature = 'abc+/=' },
  'perfil desconocido': (x) => { x.trust.signature_policy.profile = 'SIG-Z9' },
  'timestamp sin Z': (x) => { x.manifest.updated_at = '2026-12-13T12:00:00+00:00' },
}
for (const [name, mutate] of Object.entries(negatives)) {
  const x = m(); mutate(x)
  check(`rechaza: ${name}`, manifest(x) === false)
}

// Negativos: schemas de dominio (manifest items)
const b = () => structuredClone(read('examples/beauty-store-spa/public/.well-known/ncp/manifest.json'))
const domainNegatives = {
  'capability sin operation': (x) => { x.capabilities[0].operation = undefined; delete x.capabilities[0].operation },
  'offering sin name': (x) => { x.offerings[0].name = undefined; delete x.offerings[0].name },
  'payment_method sin type': (x) => { x.payment_methods[0].type = undefined; delete x.payment_methods[0].type },
  'capability sin id': (x) => { x.capabilities[0].id = undefined; delete x.capabilities[0].id },
  'offering type inválido': (x) => { x.offerings[0].type = 'subscription-box' },
  'offering duration unit inválida': (x) => { x.offerings[2].duration = { value: 60, unit: 'weeks' } },
  'payment_method país inválido': (x) => { x.payment_methods[0].countries = ['colombia'] },
  'payment_method modo inválido': (x) => { x.payment_methods[1].payment_modes = ['crypto'] },
  'policy refund_percent fuera de rango': (x) => { x.policies.refund.refund_percent = 150 },
}
for (const [name, mutate] of Object.entries(domainNegatives)) {
  const x = b(); mutate(x)
  check(`rechaza: ${name}`, manifest(x) === false)
}
const ks = get('manifest/keyset.schema.json')
const k = structuredClone(read('examples/manifests/hotel-caribe.keys.json'))
k.keys[0].ncp.purposes = ['payments']
check('rechaza: propósito de clave desconocido', ks(k) === false)

// Checks semánticos de consistencia (referencias cruzadas)
function semanticChecks(manifest, label) {
  const ids = (arr) => (arr || []).map((x) => x.id)
  const dupes = (arr) => arr.filter((v, i) => arr.indexOf(v) !== i)
  const capIds = new Set(ids(manifest.capabilities))
  const pmIds = new Set(ids(manifest.payment_methods))
  const policyIds = new Set(Object.keys(manifest.policies || {}))
  const errors = []

  for (const [name, arr] of [['capabilities', ids(manifest.capabilities)], ['offerings', ids(manifest.offerings)], ['payment_methods', ids(manifest.payment_methods)]]) {
    const d = dupes(arr)
    if (d.length) errors.push(`${name} IDs duplicados: ${d.join(',')}`)
  }
  for (const o of manifest.offerings || []) {
    for (const cid of o.capability_ids || []) if (!capIds.has(cid)) errors.push(`offering ${o.id}: capability_id inexistente ${cid}`)
    for (const ref of ['cancellation_policy_ref', 'deposit_policy_ref', 'no_show_policy_ref']) {
      const v = o.booking?.[ref]
      if (v && !policyIds.has(v)) errors.push(`offering ${o.id}: policy ref inexistente ${v}`)
    }
  }
  const checkPmRefs = (where, arr) => { for (const id of arr || []) if (!pmIds.has(id)) errors.push(`${where}: payment_method_id inexistente ${id}`) }
  for (const [pname, p] of Object.entries(manifest.policies || {})) {
    checkPmRefs(`policy ${pname}`, p.allowed_payment_method_ids)
    for (const [stageName, stage] of Object.entries(p.stages || {})) checkPmRefs(`policy ${pname}.stages.${stageName}`, stage.allowed_payment_method_ids)
  }
  check(`${label}: referencias/IDs consistentes`, errors.length === 0 || (console.log(errors), false))
}

semanticChecks(read('examples/beauty-store-spa/public/.well-known/ncp/manifest.json'), 'beauty-store-spa manifest')

// Negativo semántico: referencia rota
{
  const x = b()
  x.offerings[0].capability_ids.push('cap-no-existe')
  const errs = []
  const capIds = new Set((x.capabilities || []).map((c) => c.id))
  for (const o of x.offerings || []) for (const cid of o.capability_ids || []) if (!capIds.has(cid)) errs.push(cid)
  check('rechaza: capability_id referenciado inexistente', errs.includes('cap-no-existe'))
}
{
  const x = b()
  x.policies.payment_terms.stages.deposit.allowed_payment_method_ids = ['pm-no-existe']
  const pmIds = new Set((x.payment_methods || []).map((p) => p.id))
  const bad = (x.policies.payment_terms.stages.deposit.allowed_payment_method_ids || []).some((id) => !pmIds.has(id))
  check('rechaza: payment_method_id referenciado inexistente', bad === true)
}

if (failures) { console.error(`\n${failures} comprobación(es) fallaron`); process.exit(1) }
console.log('\nTodo correcto')
