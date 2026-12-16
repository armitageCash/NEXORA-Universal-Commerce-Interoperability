<script setup lang="ts">
import type { TrustLevel } from '@nexora/registry-client'

defineProps<{ level: TrustLevel }>()
</script>

<template>
  <span class="badge" :data-level="level" :title="`Nivel de confianza T${level}`">T{{ level }}</span>
</template>
