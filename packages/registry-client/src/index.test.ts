import { describe, expect, it } from 'vitest'
import { ApiError, RegistryClient } from './index'

function fakeFetch(status: number, body: unknown) {
  const calls: string[] = []
  const f = async (url: string) => {
    calls.push(url)
    return { ok: status >= 200 && status < 300, status, json: async () => body }
  }
  return { f, calls }
}

describe('RegistryClient', () => {
  it('construye la consulta de búsqueda omitiendo vacíos', async () => {
    const { f, calls } = fakeFetch(200, { items: [], total: 0 })
    const c = new RegistryClient('https://r.example/', f)
    await c.search({ q: 'hotel', profile: '', min_trust: 1, jurisdiction: undefined })
    expect(calls[0]).toBe('https://r.example/v1/search?q=hotel&min_trust=1')
  })

  it('codifica el identificador al resolver', async () => {
    const { f, calls } = fakeFetch(200, {})
    await new RegistryClient('https://r.example', f).resolve('ncp:entity:co:business:hotel-caribe')
    expect(calls[0]).toBe('https://r.example/v1/resolve/ncp%3Aentity%3Aco%3Abusiness%3Ahotel-caribe')
  })

  it('convierte Problem Details en ApiError', async () => {
    const { f } = fakeFetch(404, { status: 404, title: 'No encontrado', code: 'NCP_NOT_FOUND' })
    await expect(new RegistryClient('https://r.example', f).getEntity('x')).rejects.toMatchObject({
      status: 404,
      problem: { code: 'NCP_NOT_FOUND' },
    })
    await expect(new RegistryClient('https://r.example', f).getEntity('x')).rejects.toBeInstanceOf(ApiError)
  })

  it('envía el token si existe', async () => {
    let headers: Record<string, string> | undefined
    const f = async (_: string, init?: { headers?: Record<string, string> }) => {
      headers = init?.headers
      return { ok: true, status: 200, json: async () => ({}) }
    }
    await new RegistryClient('https://r.example', f, () => 'abc').getRegistryInfo()
    expect(headers?.authorization).toBe('Bearer abc')
  })
})
