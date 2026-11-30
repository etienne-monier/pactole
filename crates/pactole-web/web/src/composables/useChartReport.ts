import { computed, type Ref } from 'vue'

import { useAsync } from '@/composables/useAsync'

/**
 * Loads a report and, when charts need a different request than the table,
 * a second one.
 *
 * `chartParamsOf` returns the chart request for the table's parameters, or
 * `null` when the table's response can be charted as is. `chartResponse`
 * always holds the response the charts must draw.
 */
export function useChartReport<P, R>(
  params: Readonly<Ref<P>>,
  fetcher: (params: P, signal: AbortSignal) => Promise<R>,
  chartParamsOf: (params: P) => P | null,
) {
  const chartParams = computed(() => chartParamsOf(params.value))
  const main = useAsync((signal) => fetcher(params.value, signal))
  const chart = useAsync((signal) => fetcher(chartParams.value ?? params.value, signal))

  const chartResponse = computed(() => (chartParams.value ? chart.data.value : main.data.value))
  const chartLoading = computed(() => (chartParams.value ? chart.loading.value : main.loading.value))
  const chartError = computed(() => (chartParams.value ? chart.error.value : null))

  async function run(): Promise<void> {
    await Promise.all([main.run(), chartParams.value ? chart.run() : Promise.resolve()])
  }

  return { main, chartParams, chartResponse, chartLoading, chartError, run }
}
