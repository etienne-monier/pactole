<script setup lang="ts">
import { computed } from 'vue'

import type { Amount } from '@/api/types'
import AmountText from '@/components/AmountText.vue'
import Sparkline from '@/components/Sparkline.vue'

const props = defineProps<{
  label: string
  amounts: readonly Amount[]
  /** Change since the previous period, already computed by the server. */
  change?: readonly Amount[] | null
  changeLabel?: string
  hint?: string
  sparkline?: readonly (number | null)[]
  color?: string
}>()

const changeTone = computed(() => {
  const first = props.change?.[0]?.number
  if (!first || /^-?0*(\.0*)?$/.test(first)) return 'neutral'
  return first.startsWith('-') ? 'negative' : 'positive'
})
const changeIcon = computed(() =>
  changeTone.value === 'positive'
    ? 'mdi-arrow-top-right'
    : changeTone.value === 'negative'
      ? 'mdi-arrow-bottom-right'
      : 'mdi-arrow-right',
)
</script>

<template>
  <VCard class="kpi-card">
    <VCardText class="kpi-body">
      <div class="kpi-label">{{ label }}</div>
      <div class="kpi-value"><AmountText :amounts="amounts" /></div>
      <div v-if="change" class="kpi-change" :class="`kpi-change--${changeTone}`">
        <VIcon :icon="changeIcon" size="small" />
        <AmountText :amounts="change" />
        <span v-if="changeLabel" class="kpi-change-label">{{ changeLabel }}</span>
      </div>
      <div v-if="hint" class="kpi-hint">{{ hint }}</div>
      <slot />
      <Sparkline v-if="sparkline" :values="sparkline" :color="color" class="kpi-sparkline" />
    </VCardText>
  </VCard>
</template>

<style scoped>
.kpi-card {
  height: 100%;
}
.kpi-body {
  display: flex;
  flex-direction: column;
  gap: 0.25rem;
  height: 100%;
}
.kpi-label {
  font-size: 0.8rem;
  font-weight: 500;
  letter-spacing: 0.04em;
  opacity: 0.7;
  text-transform: uppercase;
}
.kpi-value {
  font-size: 1.5rem;
  font-weight: 600;
}
.kpi-value :deep(.amount-text) {
  white-space: normal;
}
.kpi-change {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 0.25rem;
  font-size: 0.85rem;
}
.kpi-change--positive {
  color: rgb(var(--v-theme-success));
}
.kpi-change--negative {
  color: rgb(var(--v-theme-error));
}
.kpi-change-label,
.kpi-hint {
  font-size: 0.8rem;
  opacity: 0.7;
  color: rgb(var(--v-theme-on-surface));
}
.kpi-sparkline {
  margin-top: auto;
}
@media (max-width: 600px) {
  .kpi-value {
    font-size: 1.25rem;
  }
}
</style>
