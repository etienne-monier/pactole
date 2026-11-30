<script setup lang="ts">
import { LineChart } from 'echarts/charts'
import { GridComponent } from 'echarts/components'
import { use } from 'echarts/core'
import { CanvasRenderer } from 'echarts/renderers'
import { computed } from 'vue'
import VChart from 'vue-echarts'

import { usePrivacyMode } from '@/composables/usePrivacyMode'
import { buildSparklineOption } from '@/utils/charts'

use([LineChart, GridComponent, CanvasRenderer])

const props = withDefaults(defineProps<{ values: readonly (number | null)[]; color?: string }>(), {
  color: '#3d5afe',
})

const { amountsHidden } = usePrivacyMode()
const option = computed(() => buildSparklineOption(props.values, props.color))
const drawable = computed(() => props.values.filter((value) => value !== null).length > 1)
</script>

<template>
  <VChart
    v-if="drawable"
    :option="option"
    autoresize
    class="sparkline"
    :class="{ 'sparkline--hidden': amountsHidden }"
    aria-hidden="true"
  />
</template>

<style scoped>
.sparkline {
  height: 40px;
  width: 100%;
}
.sparkline--hidden {
  filter: blur(4px);
}
</style>
