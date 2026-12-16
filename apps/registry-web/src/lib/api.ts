import { RegistryClient } from '@nexora/registry-client'

export const api = new RegistryClient(import.meta.env.VITE_REGISTRY_API_URL ?? 'http://localhost:3000')
