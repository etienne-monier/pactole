<script setup lang="ts">
import { ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'

import { fetchRegister } from '@/api/client'
import type { RegisterEntry, Valuation } from '@/api/types'
import ErrorAlert from '@/components/ErrorAlert.vue'
import LoadingBlock from '@/components/LoadingBlock.vue'
import ValuationDetails from '@/components/ValuationDetails.vue'

const props = defineProps<{ modelValue: boolean; date: string | null; currency?: string }>()
const emit = defineEmits<{ 'update:modelValue': [value: boolean] }>()
const { t } = useI18n()
const entries = ref<RegisterEntry[]>([])
const valuation = ref<Valuation | null>(null)
const loading = ref(false)
const error = ref<unknown>(null)

watch(() => [props.modelValue, props.date] as const, async ([open, date]) => {
  if (!open || !date) return
  loading.value = true
  error.value = null
  try {
    const response = await fetchRegister({
      from: date,
      to: date,
      ...(props.currency ? { convert_to: props.currency, at: date } : {}),
    })
    entries.value = response.data.entries
    valuation.value = response.data.valuation
  } catch (cause) {
    error.value = cause
  } finally {
    loading.value = false
  }
})
</script>

<template>
  <VDialog :model-value="modelValue" max-width="900" @update:model-value="emit('update:modelValue', $event)">
    <VCard>
      <VCardTitle>{{ t('dashboard.dayDetail') }} — {{ date }}</VCardTitle>
      <VCardText>
        <LoadingBlock v-if="loading" />
        <ErrorAlert v-else-if="error" :error="error" />
        <template v-else>
          <ValuationDetails :valuation="valuation" />
          <VTable v-if="entries.length > 0" density="compact">
            <thead><tr><th>{{ t('common.payee') }}</th><th>{{ t('common.account') }}</th><th>{{ t('common.amount') }}</th><th>{{ t('common.balance') }}</th></tr></thead>
            <tbody><tr v-for="(entry, index) in entries" :key="`${entry.account}-${index}`"><td>{{ entry.payee || entry.narration || '—' }}</td><td>{{ entry.account }}</td><td>{{ entry.amount?.number ?? '—' }} {{ entry.amount?.commodity ?? '' }}</td><td>{{ entry.balance.map((amount) => `${amount.number} ${amount.commodity}`).join(', ') }}</td></tr></tbody>
          </VTable>
          <p v-else class="text-medium-emphasis">{{ t('dashboard.noActivity') }}</p>
        </template>
      </VCardText>
      <VCardActions><VSpacer /><VBtn @click="emit('update:modelValue', false)">{{ t('common.close') }}</VBtn></VCardActions>
    </VCard>
  </VDialog>
</template>
