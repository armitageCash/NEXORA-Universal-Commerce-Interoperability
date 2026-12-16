<script setup lang="ts">
import { Link, Outlet } from '@tanstack/vue-router'
</script>

<template>
  <header class="top">
    <Link to="/" class="brand">NEXORA <small>Registry</small></Link>
    <span class="tag">provisional</span>
  </header>
  <main class="page"><Outlet /></main>
</template>
