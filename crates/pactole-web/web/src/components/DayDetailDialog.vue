<script setup lang="ts">
import { ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'

import { fetchRegister } from '@/api/client'
import type { RegisterEntry, Valuation } from '@/api/types'
import AmountText from '@/components/AmountText.vue'
import ErrorAlert from '@/components/ErrorAlert.vue'
import LoadingBlock from '@/components/LoadingBlock.vue'
import ValuationDetails from '@/components/ValuationDetails.vue'
import { formatDate } from '@/i18n/format'

const props = defineProps<{ modelValue: boolean; date: string | null; currency?: string }>()
const emit = defineEmits<{ 'update:modelValue': [value: boolean] }>()
const { t, locale } = useI18n()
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
      <VCardTitle>{{ t('dashboard.dayDetail') }} — {{ date ? formatDate(date, locale) : '' }}</VCardTitle>
      <VCardText>
        <LoadingBlock v-if="loading" />
        <ErrorAlert v-else-if="error" :error="error" />
        <template v-else>
          <ValuationDetails :valuation="valuation" />
          <div v-if="entries.length > 0" class="table-wrapper">
            <VTable density="compact">
              <thead>
                <tr>
                  <th scope="col">{{ t('common.payee') }}</th>
                  <th scope="col">{{ t('common.account') }}</th>
                  <th scope="col" class="text-right">{{ t('common.amount') }}</th>
                  <th scope="col" class="text-right">{{ t('register.balanceHistory') }}</th>
                </tr>
              </thead>
              <tbody>
                <tr v-for="(entry, index) in entries" :key="`${entry.account}-${index}`">
                  <td>{{ entry.payee || entry.narration || '—' }}</td>
                  <td>{{ entry.account }}</td>
                  <td class="text-right"><AmountText :amounts="entry.amount ? [entry.amount] : []" /></td>
                  <td class="text-right"><AmountText :amounts="entry.balance" /></td>
                </tr>
              </tbody>
            </VTable>
          </div>
          <p v-else class="text-medium-emphasis">{{ t('dashboard.noActivity') }}</p>
        </template>
      </VCardText>
      <VCardActions><VSpacer /><VBtn @click="emit('update:modelValue', false)">{{ t('common.close') }}</VBtn></VCardActions>
    </VCard>
  </VDialog>
</template>

<style scoped>
.table-wrapper {
  overflow-x: auto;
}
</style>
