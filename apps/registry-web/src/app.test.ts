import { describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'

vi.mock('./lib/api', () => ({
  api: {
    search: vi.fn(async () => ({
      total: 1,
      items: [
        {
          id: 'ncp:entity:co:business:hotel-caribe',
          name: 'Hotel Caribe',
          jurisdiction: 'CO',
          entity_type: 'business',
          status: 'listed',
          trust_level: 1,
          profiles: ['BOOKABLE', 'PAYABLE'],
          operations: ['availability.query'],
        },
      ],
    })),
    resolve: vi.fn(),
  },
}))

import App from './App.vue'
import { router } from './router'

describe('Registry Web', () => {
  it('muestra la búsqueda con resultados en una tabla de TanStack', async () => {
    await router.navigate({ to: '/' })
    const wrapper = mount(App, {
      global: { plugins: [[VueQueryPlugin, { queryClient: new QueryClient() }]] },
    })
    await flushPromises()
    await vi.waitFor(() => expect(wrapper.text()).toContain('Hotel Caribe'))
    expect(wrapper.text()).toContain('Buscar entidades')
    expect(wrapper.find('table').exists()).toBe(true)
    expect(wrapper.text()).toContain('T1')
    expect(wrapper.text()).toContain('BOOKABLE, PAYABLE')
  })
})
