<script setup lang="ts">
import { computed, reactive } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { Link } from '@tanstack/vue-router'
import { FlexRender, createColumnHelper, getCoreRowModel, useVueTable } from '@tanstack/vue-table'
import type { EntitySummary, SearchParams, TrustLevel } from '@nexora/registry-client'
import { api } from '../../lib/api'
import TrustBadge from '../../components/TrustBadge.vue'

const filters = reactive<{ q: string; profile: string; jurisdiction: string; min_trust: TrustLevel | '' }>({
  q: '',
  profile: '',
  jurisdiction: '',
  min_trust: '',
})

const params = computed<SearchParams>(() => ({
  q: filters.q.trim() || undefined,
  profile: filters.profile || undefined,
  jurisdiction: filters.jurisdiction.trim().toUpperCase() || undefined,
  min_trust: filters.min_trust === '' ? undefined : filters.min_trust,
  limit: 25,
}))

const { data, isPending, isError, error } = useQuery({
  queryKey: ['search', params],
  queryFn: () => api.search(params.value),
})

const col = createColumnHelper<EntitySummary>()
const columns = [
  col.accessor('name', { header: 'Entidad' }),
  col.accessor('jurisdiction', { header: 'Jur.' }),
  col.accessor('entity_type', { header: 'Tipo' }),
  col.accessor('trust_level', { header: 'Confianza' }),
  col.accessor((r) => r.profiles.join(', '), { id: 'profiles', header: 'Perfiles' }),
]

const table = useVueTable({
  get data() {
    return data.value?.items ?? []
  },
  columns,
  getCoreRowModel: getCoreRowModel(),
})
</script>

<template>
  <section>
    <h1>Buscar entidades</h1>
    <div class="filters">
      <input v-model="filters.q" type="search" placeholder="Buscar por nombre o descripción…" aria-label="Buscar" />
      <select v-model="filters.profile" aria-label="Perfil">
        <option value="">Cualquier perfil</option>
        <option value="BOOKABLE">BOOKABLE</option>
        <option value="PAYABLE">PAYABLE</option>
      </select>
      <input v-model="filters.jurisdiction" maxlength="2" placeholder="País (CO)" aria-label="Jurisdicción" size="6" />
      <select v-model="filters.min_trust" aria-label="Confianza mínima">
        <option value="">Cualquier confianza</option>
        <option v-for="n in [1, 2, 3, 4]" :key="n" :value="n">≥ T{{ n }}</option>
      </select>
    </div>

    <p v-if="isPending" role="status">Cargando…</p>
    <p v-else-if="isError" role="alert" class="error">No se pudo consultar el registro: {{ (error as Error).message }}</p>
    <template v-else>
      <p class="muted">{{ data?.total ?? 0 }} resultado(s)</p>
      <table v-if="table.getRowModel().rows.length">
        <thead>
          <tr v-for="hg in table.getHeaderGroups()" :key="hg.id">
            <th v-for="h in hg.headers" :key="h.id">
              <FlexRender :render="h.column.columnDef.header" :props="h.getContext()" />
            </th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="row in table.getRowModel().rows" :key="row.id">
            <td v-for="cell in row.getVisibleCells()" :key="cell.id">
              <Link v-if="cell.column.id === 'name'" to="/entities/$ncpId" :params="{ ncpId: row.original.id }">
                {{ row.original.name }}
              </Link>
              <TrustBadge v-else-if="cell.column.id === 'trust_level'" :level="row.original.trust_level" />
              <FlexRender v-else :render="cell.column.columnDef.cell" :props="cell.getContext()" />
            </td>
          </tr>
        </tbody>
      </table>
      <p v-else class="muted">Sin resultados.</p>
    </template>
  </section>
</template>
