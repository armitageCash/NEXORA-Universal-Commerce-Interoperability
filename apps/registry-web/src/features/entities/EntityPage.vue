<script setup lang="ts">
import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { Link, useParams } from '@tanstack/vue-router'
import { api } from '../../lib/api'
import TrustBadge from '../../components/TrustBadge.vue'

const params = useParams({ from: '/entities/$ncpId' })
const ncpId = computed(() => params.value.ncpId)

const { data, isPending, isError, error } = useQuery({
  queryKey: ['resolve', ncpId],
  queryFn: () => api.resolve(ncpId.value),
})
</script>

<template>
  <section>
    <p><Link to="/">← Volver a la búsqueda</Link></p>
    <p v-if="isPending" role="status">Cargando…</p>
    <p v-else-if="isError" role="alert" class="error">No se pudo resolver {{ ncpId }}: {{ (error as Error).message }}</p>
    <template v-else-if="data">
      <h1>{{ data.entity.name }} <TrustBadge :level="data.entity.trust_level" /></h1>
      <p class="muted mono">{{ data.entity.id }}</p>
      <p v-if="data.entity.description">{{ data.entity.description }}</p>

      <h2>Verificación</h2>
      <p v-if="data.verification">
        {{ data.verification.verified ? 'Verificado' : 'No verificado' }} · perfil
        <code>{{ data.verification.policy.effective_profile }}</code> · firmas post-cuánticas válidas:
        {{ data.verification.policy.pq_signatures_valid }}
      </p>
      <p v-else class="muted">El registro no devolvió evidencia. Verifique localmente el manifiesto (Anexo A.10).</p>

      <h2>Manifiesto</h2>
      <pre>{{ JSON.stringify(data.manifest, null, 2) }}</pre>
    </template>
  </section>
</template>
