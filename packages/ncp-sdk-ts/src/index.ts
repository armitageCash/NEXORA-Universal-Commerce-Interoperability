// Espejo TypeScript de crates/ncp-core. Debe mantenerse en paridad con Rust (las pruebas de
// conformance/ comparan ambos con los mismos vectores).

export const ENTITY_ID_RE = /^ncp:entity:[a-z]{2}:(business|individual|organization):[a-z0-9]+(-[a-z0-9]+)*$/
export const KEY_ID_RE = /^ncp:key:sha256:[A-Za-z0-9_-]{43}$/

export function isEntityId(s: string): boolean {
  if (!ENTITY_ID_RE.test(s)) return false
  const slug = s.split(':')[4] ?? ''
  return slug.length >= 3 && slug.length <= 63
}

export const isKeyId = (s: string): boolean => KEY_ID_RE.test(s)

export function base64urlEncode(bytes: Uint8Array): string {
  let bin = ''
  for (const b of bytes) bin += String.fromCharCode(b)
  return btoa(bin).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '')
}

export type AlgStatus = 'required' | 'recommended' | 'should' | 'optional' | 'deprecated' | 'experimental' | 'reserved' | 'prohibited'

export interface AlgInfo {
  jose: string
  pq: boolean
  status: AlgStatus
}

/** Subconjunto estable del registro de Anexo A.6. */
export const ALGORITHMS: readonly AlgInfo[] = [
  { jose: 'Ed25519', pq: false, status: 'required' },
  { jose: 'ES256', pq: false, status: 'should' },
  { jose: 'ES384', pq: false, status: 'optional' },
  { jose: 'ML-DSA-44', pq: true, status: 'optional' },
  { jose: 'ML-DSA-65', pq: true, status: 'required' },
  { jose: 'ML-DSA-87', pq: true, status: 'should' },
  { jose: 'SLH-DSA-SHA2-192s', pq: true, status: 'optional' },
  { jose: 'FN-DSA-512', pq: true, status: 'reserved' },
  { jose: 'none', pq: false, status: 'prohibited' },
]

export const PROFILES = {
  'SIG-C1': ['Ed25519'],
  'SIG-H1': ['Ed25519', 'ML-DSA-65'],
  'SIG-P1': ['ML-DSA-65'],
  'SIG-H2': ['ES384', 'ML-DSA-87'],
  'SIG-A1': ['ML-DSA-87', 'SLH-DSA-SHA2-192s'],
} as const satisfies Record<string, readonly string[]>

export type ProfileId = keyof typeof PROFILES

/** ¿Los algoritmos con firma válida satisfacen el perfil? (Anexo A.7) */
export function profileSatisfied(profile: ProfileId, valid: readonly string[]): boolean {
  return PROFILES[profile].every((a) => valid.includes(a))
}
