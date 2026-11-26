<script setup lang="ts">
import { CalendarComponent, TooltipComponent, VisualMapComponent } from 'echarts/components'
import { HeatmapChart } from 'echarts/charts'
import { use } from 'echarts/core'
import { CanvasRenderer } from 'echarts/renderers'
import { computed } from 'vue'
import VChart from 'vue-echarts'

import { calendarPoints } from '@/utils/daily'
import type { DailyFlowDay } from '@/api/types'

use([CalendarComponent, TooltipComponent, VisualMapComponent, HeatmapChart, CanvasRenderer])

const props = defineProps<{ days: DailyFlowDay[]; commodity: string; from: string; to: string }>()
const emit = defineEmits<{ select: [date: string] }>()

const points = computed(() => calendarPoints(props.days, props.commodity, props.from, props.to))
const exact = computed(() => new Map(points.value))
const scale = computed(() => Math.max(1, ...points.value.map(([, value]) => Math.abs(Number(value)))))
const option = computed(() => ({
  animation: false,
  tooltip: {
    formatter: (params: { data: [string, string] }) => `${params.data[0]}: ${exact.value.get(params.data[0]) ?? '0'} ${props.commodity}`,
  },
  visualMap: { min: -scale.value, max: scale.value, calculable: true, orient: 'horizontal', left: 'center', bottom: 0, inRange: { color: ['#c62828', '#eeeeee', '#2e7d32'] } },
  calendar: { range: [props.from, props.to], cellSize: ['auto', 18], left: 40, right: 20, top: 20, bottom: 40, splitLine: { show: true }, itemStyle: { borderWidth: 1, borderColor: '#fff' } },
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
  <VChart :option="option" autoresize class="activity-calendar" @click="clicked" />
</template>

<style scoped>
.activity-calendar { height: 300px; }
</style>
