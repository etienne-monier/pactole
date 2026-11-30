<script setup lang="ts">
import { CalendarComponent, TooltipComponent, VisualMapComponent } from 'echarts/components'
import { HeatmapChart } from 'echarts/charts'
import { use } from 'echarts/core'
import { CanvasRenderer } from 'echarts/renderers'
import { computed } from 'vue'
import VChart from 'vue-echarts'
import { useI18n } from 'vue-i18n'

import type { DailyFlowDay } from '@/api/types'
import { useChartTheme, useDarkTheme } from '@/composables/useChartFormat'
import { usePrivacyMode } from '@/composables/usePrivacyMode'
import { formatDate, formatDecimal } from '@/i18n/format'
import { CALENDAR_EMPTY } from '@/utils/chartTheme'
import { HIDDEN_AMOUNT, chartTooltipBase, escapeHtml } from '@/utils/charts'
import { calendarPoints, intensityThresholds } from '@/utils/daily'

use([CalendarComponent, TooltipComponent, VisualMapComponent, HeatmapChart, CanvasRenderer])

const props = defineProps<{ days: DailyFlowDay[]; commodity: string; from: string; to: string }>()
const emit = defineEmits<{ select: [date: string] }>()

const { locale } = useI18n()
const { amountsHidden } = usePrivacyMode()
const theme = useChartTheme()
const dark = useDarkTheme()

const points = computed(() => calendarPoints(props.days, 'expenses', props.commodity, props.from, props.to))
const exact = computed(() => new Map(points.value))
const INTENSITY_COLORS = ['#ffe0b2', '#ffb74d', '#f57c00', '#bf360c']

// Days without expenses stay neutral; the others are split by quartile.
const pieces = computed(() => {
  const thresholds = intensityThresholds(points.value.map(([, value]) => Number(value)))
  const bounds = [0, ...thresholds]
  return [
    { value: 0, color: dark.value ? CALENDAR_EMPTY.dark : CALENDAR_EMPTY.light },
    ...bounds.map((lower, index) => {
      const upper = bounds[index + 1]
      const color = INTENSITY_COLORS[Math.min(index, INTENSITY_COLORS.length - 1)]
      return upper === undefined ? { gt: lower, color } : { gt: lower, lte: upper, color }
    }),
  ]
})

function tooltip(params: unknown): string {
  const data = (params as { data?: unknown }).data
  const date = Array.isArray(data) && typeof data[0] === 'string' ? data[0] : ''
  const amount = amountsHidden.value
    ? HIDDEN_AMOUNT
    : formatDecimal(exact.value.get(date) ?? '0', locale.value, props.commodity)
  return `${escapeHtml(formatDate(date, locale.value))}<br/>${escapeHtml(`${amount} ${props.commodity}`)}`
}

const option = computed(() => ({
  animation: false,
  tooltip: { ...chartTooltipBase(), formatter: tooltip },
  visualMap: { type: 'piecewise', pieces: pieces.value, show: false },
  calendar: { range: [props.from, props.to], cellSize: ['auto', 18], left: 40, right: 20, top: 20, bottom: 8, splitLine: { show: true }, itemStyle: { borderWidth: 1 } },
  series: [{ type: 'heatmap', coordinateSystem: 'calendar', calendarIndex: 0, data: points.value.map(([date, value]) => [date, Number(value)]) }],
}))

function clicked(params: unknown): void {
  if (typeof params !== 'object' || params === null) return
  const event = params as { componentType?: string; data?: unknown }
  if (event.componentType !== 'series' || !Array.isArray(event.data) || typeof event.data[0] !== 'string') return
  emit('select', event.data[0])
}
</script>

<template>
  <VChart
    :option="option"
    :theme="theme"
    autoresize
    class="activity-calendar"
    :class="{ 'activity-calendar--hidden': amountsHidden }"
    @click="clicked"
  />
</template>

<style scoped>
.activity-calendar { height: 200px; }
.activity-calendar--hidden {
  filter: blur(8px);
  user-select: none;
}
</style>
