<script setup lang="ts">
import { useI18n } from 'vue-i18n'

defineProps<{
  /** Commodity the key figures and charts are shown in, when resolved. */
  currency: string
  /** Whether the amounts were converted into `currency`. */
  converted: boolean
  /** Whether the user has to choose a currency. */
  needsCurrency: boolean
  /** Commodities without a quote to convert them. */
  missing: readonly string[]
}>()

const { t } = useI18n()
</script>

<template>
  <VAlert v-if="needsCurrency" type="info" variant="tonal" density="compact">
    {{ t('summary.currencyPrompt') }}
  </VAlert>
  <div v-else-if="converted && currency" class="text-caption text-medium-emphasis">
    {{ t('summary.valuedIn', { currency }) }}
  </div>
  <VAlert v-if="missing.length > 0" type="warning" variant="tonal" density="compact">
    {{ t('summary.conversionMissing', { commodities: missing.join(', ') }) }}
  </VAlert>
</template>
