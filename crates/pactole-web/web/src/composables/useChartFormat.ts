import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { useDisplay, useTheme } from 'vuetify'

import { usePrivacyMode } from '@/composables/usePrivacyMode'
import { chartNumber, formatAxisNumber, formatDecimal } from '@/i18n/format'
import { chartTheme } from '@/utils/chartTheme'
import type { ChartOptions } from '@/utils/charts'

/** Whether the active interface theme is dark. */
export function useDarkTheme() {
  const theme = useTheme()
  return computed(() => theme.global.current.value.dark)
}

/** ECharts theme following the interface theme. */
export function useChartTheme() {
  const dark = useDarkTheme()
  return computed(() => chartTheme(dark.value))
}

/** Chart formatting options following the locale, the screen size and the privacy mode. */
export function useChartFormat() {
  const { locale } = useI18n()
  const { smAndDown } = useDisplay()
  const { amountsHidden } = usePrivacyMode()
  return computed<ChartOptions>(() => ({
    format: (value, commodity) => formatDecimal(value, locale.value, commodity),
    axisFormat: (value) => formatAxisNumber(chartNumber(value) ?? 0, locale.value),
    compact: smAndDown.value,
    hideAmounts: amountsHidden.value,
  }))
}
