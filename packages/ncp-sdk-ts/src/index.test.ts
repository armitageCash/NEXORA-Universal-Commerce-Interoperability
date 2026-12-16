import { describe, expect, it } from 'vitest'
import { ALGORITHMS, base64urlEncode, isEntityId, isKeyId, profileSatisfied } from './index'

describe('identificadores', () => {
  it('acepta el ejemplo de la spec', () => expect(isEntityId('ncp:entity:co:business:hotel-caribe')).toBe(true))
  it.each([
    'ncp:entity:COL:business:hotel',
    'ncp:entity:co:shop:hotel',
    'ncp:entity:co:business:ab',
    'ncp:entity:co:business:Hotel',
    'ncp:entity:co:business:hotel--x',
  ])('rechaza %s', (s) => expect(isEntityId(s)).toBe(false))
  it('kid', () => {
    expect(isKeyId(`ncp:key:sha256:${'A'.repeat(43)}`)).toBe(true)
    expect(isKeyId(`ncp:key:sha256:${'A'.repeat(42)}`)).toBe(false)
  })
})

describe('base64url (vectores RFC 4648)', () => {
  it.each([['', ''], ['f', 'Zg'], ['fo', 'Zm8'], ['foo', 'Zm9v'], ['foob', 'Zm9vYg'], ['foobar', 'Zm9vYmFy']])('%j', (p, e) =>
    expect(base64urlEncode(new TextEncoder().encode(p))).toBe(e),
  )
  it('alfabeto url-safe', () => expect(base64urlEncode(new Uint8Array([0xfb, 0xff]))).toBe('-_8'))
})

describe('perfiles', () => {
  it('el híbrido exige ambas patas', () => {
    expect(profileSatisfied('SIG-H1', ['Ed25519', 'ML-DSA-65'])).toBe(true)
    expect(profileSatisfied('SIG-H1', ['Ed25519'])).toBe(false)
  })
  it('línea base obligatoria', () =>
    expect(ALGORITHMS.filter((a) => a.status === 'required').map((a) => a.jose)).toEqual(['Ed25519', 'ML-DSA-65']))
})
