// Tipos y cliente de la Discovery API (Anexo B.6). Solo lectura; la Publisher API se añade después.

export type TrustLevel = 0 | 1 | 2 | 3 | 4
export type EntityStatus = 'submitted' | 'verified' | 'listed' | 'suspended' | 'expired' | 'withdrawn'
export type EntityType = 'business' | 'individual' | 'organization'

export interface EntitySummary {
  id: string // ncp:entity:<jur>:<tipo>:<slug>
  name: string
  description?: string
  jurisdiction: string
  entity_type: EntityType
  status: EntityStatus
  trust_level: TrustLevel
  profiles: string[]
  operations: string[]
  home_domain?: string
  pq_required?: boolean
}

export interface SearchParams {
  q?: string
  profile?: string
  operation?: string
  jurisdiction?: string
  min_trust?: TrustLevel
  language?: string
  currency?: string
  limit?: number
  cursor?: string
}

export interface SearchResponse {
  items: EntitySummary[]
  total: number
  next_cursor?: string
}

/** Resultado de verificación (Anexo A.10.2). */
export interface VerificationResult {
  verified: boolean
  checked_at: string
  policy: { effective_profile: string; satisfied: boolean; pq_signatures_valid: number }
  signatures: { kid: string; alg: string; status: string; key_status: string }[]
  warnings: string[]
}

export interface ResolveResponse {
  entity: EntitySummary
  manifest: Record<string, unknown>
  keyset?: Record<string, unknown>
  attestation?: Record<string, unknown>
  verification?: VerificationResult
}

/** Problem Details (RFC 9457) con código NCP. */
export interface Problem {
  type?: string
  title?: string
  status: number
  detail?: string
  code?: string
}

export class ApiError extends Error {
  constructor(
    readonly status: number,
    readonly problem?: Problem,
  ) {
    super(problem?.title ?? `HTTP ${status}`)
    this.name = 'ApiError'
  }
}

type FetchLike = (input: string, init?: { headers?: Record<string, string> }) => Promise<{
  ok: boolean
  status: number
  json(): Promise<unknown>
}>

export class RegistryClient {
  private readonly base: string

  constructor(
    baseUrl: string,
    private readonly fetchImpl: FetchLike = (u, i) => fetch(u, i),
    private readonly token?: () => string | undefined,
  ) {
    this.base = baseUrl.replace(/\/+$/, '')
  }

  private async get<T>(path: string, params?: object): Promise<T> {
    const qs = new URLSearchParams()
    for (const [k, v] of Object.entries(params ?? {})) {
      if (v !== undefined && v !== '') qs.set(k, String(v))
    }
    const url = `${this.base}${path}${qs.size ? `?${qs}` : ''}`
    const headers: Record<string, string> = { accept: 'application/json' }
    const t = this.token?.()
    if (t) headers.authorization = `Bearer ${t}`
    const res = await this.fetchImpl(url, { headers })
    if (!res.ok) {
      let problem: Problem | undefined
      try {
        problem = (await res.json()) as Problem
      } catch {
        /* cuerpo no JSON */
      }
      throw new ApiError(res.status, problem)
    }
    return (await res.json()) as T
  }

  search(params: SearchParams = {}): Promise<SearchResponse> {
    return this.get('/v1/search', params)
  }

  resolve(ncpId: string): Promise<ResolveResponse> {
    return this.get(`/v1/resolve/${encodeURIComponent(ncpId)}`)
  }

  getEntity(ncpId: string): Promise<EntitySummary> {
    return this.get(`/v1/entities/${encodeURIComponent(ncpId)}`)
  }

  getRegistryInfo(): Promise<{ registry_id: string; visibility: 'public' | 'private'; accepted_profiles: string[] }> {
    return this.get('/.well-known/ncp/registry.json')
  }
}
