import { computed, watch } from 'vue'

import { fetchSettings } from '@/api/client'
import { useAsync } from '@/composables/useAsync'
import { useRefresh } from '@/composables/useRefresh'
import { resolveCurrency } from '@/utils/currency'

/**
 * Resolves the commodity the key figures and charts of a report page are shown
 * in: the one filtered on, then the configured reference currency, then the
 * only commodity of the ledger.
 *
 * `explicit` is the commodity to convert into (empty when none is requested);
 * `ready` is true once the settings are known, so requests do not run twice.
 */
export function useSummaryCurrency(filterCurrency: () => string) {
  const { refreshKey } = useRefresh()
  const settings = useAsync((signal) => fetchSettings({ signal }))
  watch(refreshKey, () => void settings.run(), { immediate: true })

  const configured = computed(() => settings.data.value?.data.reporting_currency ?? '')
  const explicit = computed(() => filterCurrency() || configured.value)
  const ready = computed(() => settings.data.value !== null || settings.error.value !== null)

  function resolve(observed: readonly string[]): string {
    return resolveCurrency(filterCurrency(), configured.value, observed)
  }

  return { explicit, ready, resolve }
}
