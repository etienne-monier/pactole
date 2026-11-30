<script setup lang="ts">
import type { EChartsOption } from 'echarts'
import { BarChart, LineChart } from 'echarts/charts'
import { AriaComponent, GridComponent, LegendComponent, TooltipComponent } from 'echarts/components'
import { use } from 'echarts/core'
import { CanvasRenderer } from 'echarts/renderers'
import { computed, ref } from 'vue'
import VChart from 'vue-echarts'
import { useI18n } from 'vue-i18n'
import { useDisplay } from 'vuetify'

import MaskedValue from '@/components/MaskedValue.vue'
import { useChartTheme } from '@/composables/useChartFormat'
import { usePrivacyMode } from '@/composables/usePrivacyMode'
import { formatDecimal } from '@/i18n/format'
import type { ChartData } from '@/utils/charts'
import { hasChartData } from '@/utils/charts'

use([
    BarChart,
    LineChart,
    AriaComponent,
    GridComponent,
    LegendComponent,
    TooltipComponent,
    CanvasRenderer,
])

const props = defineProps<{
    title: string
    hint?: string
    option: EChartsOption | null
    data: ChartData | null
    loading?: boolean
    /** Chart height in pixels; defaults to a screen-dependent height. */
    height?: number
}>()

const { t, locale } = useI18n()
const emit = defineEmits<{ select: [index: number] }>()
const { amountsHidden } = usePrivacyMode()
const { smAndDown } = useDisplay()
const theme = useChartTheme()
const chartHeight = computed(() => `${props.height ?? (smAndDown.value ? 240 : 320)}px`)
const mode = ref<'chart' | 'table'>('chart')

function clicked(params: unknown): void {
    const index = (params as { dataIndex?: unknown } | null)?.dataIndex
    if (typeof index === 'number') emit('select', index)
}

const drawable = computed(() => hasChartData(props.data))
const rows = computed(() => {
    const occurrences = new Map<string, number>()
    return (props.data?.categories ?? []).map((category, index) => {
        const base = `${category}:${props.data?.series.map((series) => series.name).join('|')}`
        const occurrence = occurrences.get(base) ?? 0
        occurrences.set(base, occurrence + 1)
        return {
            key: `${base}:${occurrence}`,
            category,
            values: (props.data?.series ?? []).map((series) => series.exact[index] ?? ''),
        }
    })
})
</script>

<template>
    <VCard class="chart-card">
        <VCardItem>
            <VCardTitle>{{ title }}</VCardTitle>
            <VCardSubtitle v-if="hint">{{ hint }}</VCardSubtitle>
            <template #append>
                <VBtnToggle v-model="mode" size="small" variant="outlined" divided mandatory class="chart-mode-toggle">
                    <VBtn value="chart" rounded="0" icon="mdi-chart-line" :aria-label="t('common.chart')" />
                    <VBtn value="table" rounded="0" icon="mdi-table" :aria-label="t('common.table')" />
                </VBtnToggle>
            </template>
        </VCardItem>
        <VCardText>
            <VProgressLinear v-if="loading && !drawable" indeterminate color="primary" />
            <VAlert v-else-if="!drawable" type="info" variant="tonal">{{ t('charts.empty') }}</VAlert>
            <VChart v-else-if="mode === 'chart'" :option="option ?? {}" :theme="theme" autoresize class="chart"
                :style="{ height: chartHeight }" :class="{ 'chart--hidden': amountsHidden }" @click="clicked" />
            <div v-else class="chart-table-wrapper">
                <VTable density="compact">
                    <thead>
                        <tr>
                            <th scope="col">{{ t('common.label') }}</th>
                            <th v-for="series in data?.series ?? []" :key="series.name" scope="col" class="text-right">
                                {{ series.name }}
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr v-for="row in rows" :key="row.key">
                            <td>{{ row.category }}</td>
                            <td v-for="(value, column) in row.values"
                                :key="`${row.category}-${data?.series[column]?.name ?? column}`" class="text-right">
                                <span v-if="value === ''">{{ t('charts.noValue') }}</span>
                                <MaskedValue v-else :text="formatDecimal(value, locale, data?.series[column]?.commodity)" />
                            </td>
                        </tr>
                    </tbody>
                </VTable>
            </div>
        </VCardText>
    </VCard>
</template>

<style scoped>
.chart-mode-toggle :deep(.v-btn) {
    color: rgb(var(--v-theme-primary));
}

.chart-mode-toggle :deep(.v-btn.v-btn--active) {
    background: rgb(var(--v-theme-primary));
    color: rgb(var(--v-theme-on-primary));
}

.chart-card :deep(.v-card-title),
.chart-card :deep(.v-card-subtitle) {
    white-space: normal;
}

.chart-table-wrapper {
    overflow-x: auto;
}

.chart--hidden {
    border-radius: 4px;
    filter: blur(8px);
    user-select: none;
}

</style>
