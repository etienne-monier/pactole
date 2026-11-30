<script setup lang="ts">
import { computed, watch } from 'vue'
import { useI18n } from 'vue-i18n'

import { fetchBalance, fetchNetWorth } from '@/api/client'
import type { BalanceParams } from '@/api/types'
import ChartCard from '@/components/ChartCard.vue'
import DateField from '@/components/DateField.vue'
import DiagnosticsCard from '@/components/DiagnosticsCard.vue'
import ErrorAlert from '@/components/ErrorAlert.vue'
import FilterCard from '@/components/FilterCard.vue'
import KpiCard from '@/components/KpiCard.vue'
import LoadingBlock from '@/components/LoadingBlock.vue'
import PageHeader from '@/components/PageHeader.vue'
import ReportTable from '@/components/ReportTable.vue'
import SummaryNotice from '@/components/SummaryNotice.vue'
import ValuationDetails from '@/components/ValuationDetails.vue'
import { useAsync } from '@/composables/useAsync'
import { useChartFormat } from '@/composables/useChartFormat'
import { useChartReport } from '@/composables/useChartReport'
import { useFilters } from '@/composables/useFilters'
import { useRefresh } from '@/composables/useRefresh'
import { useSummaryCurrency } from '@/composables/useSummaryCurrency'
import { translateReportLabel } from '@/i18n'
import { formatDate, formatMonth } from '@/i18n/format'
import {
  FLOW_COLORS,
  amountSeries,
  buildBarOption,
  horizontalChartHeight,
  buildLineOption,
  netWorthChartData,
  rowsToChartData,
  titledSectionRows,
  topRows,
} from '@/utils/charts'
import { observedCommodities, summaryConversion } from '@/utils/currency'
import { monthEndsUntil, todayIso } from '@/utils/dates'
import { optional, isTrue } from '@/utils/params'
import { scopeText, summaryChartParams } from '@/utils/report'
import { monthsSpanYears } from '@/utils/expenses'

const BREAKDOWN_LIMIT = 8

const { t, locale } = useI18n()
const { refreshKey } = useRefresh()

const { filters, applied, query, apply, reset, clear } = useFilters({
  as_of: todayIso(),
  depth: '',
  convert_to: '',
  at: '',
  include_warnings: 'false',
})

const includeWarnings = computed({
  get: () => isTrue(filters.include_warnings),
  set: (value: boolean) => {
    filters.include_warnings = value ? 'true' : 'false'
  },
})

const params = computed<BalanceParams>(() => {
  const value = applied.value
  const result: BalanceParams = {
    as_of: optional(value.as_of),
    depth: optional(value.depth),
  }
  const convertTo = optional(value.convert_to)
  if (convertTo) {
    result.convert_to = convertTo
    const at = optional(value.at)
    if (at) {
      result.at = at
    }
  }
  if (isTrue(value.include_warnings)) {
    result.include_warnings = true
  }
  return result
})

const filterCurrency = computed(() => optional(applied.value.convert_to) ?? '')
const summary = useSummaryCurrency(() => filterCurrency.value)
const conversion = computed(() =>
  summaryConversion(summary.explicit.value, filterCurrency.value, optional(applied.value.at) ?? ''),
)

const { main, chartResponse, chartLoading, chartError, run } = useChartReport(
  params,
  (value, signal) => fetchBalance(value, { signal }),
  (value) => summaryChartParams(value, summary.explicit.value),
)
const { data, error, loading } = main

// One more month end than displayed, so the first displayed month has a change.
const worthDates = computed(() => monthEndsUntil(optional(applied.value.as_of) ?? todayIso(), 13))
const worth = useAsync((signal) =>
  fetchNetWorth(worthDates.value, conversion.value, { signal }),
)

watch([params, refreshKey, summary.ready, summary.explicit], () => {
  if (!summary.ready.value) return
  void run()
  void worth.run()
}, { immediate: true })

const report = computed(() => data.value?.data ?? null)
const diagnostics = computed(() => data.value?.diagnostics ?? [])

const points = computed(() => worth.data.value?.data.points ?? [])
const latest = computed(() => points.value[points.value.length - 1] ?? null)
const shown = computed(() => points.value.slice(1))
const observed = computed(() =>
  observedCommodities(latest.value?.assets, latest.value?.liabilities, latest.value?.net_worth),
)
const currency = computed(() => summary.resolve(observed.value))
const needsCurrency = computed(() => !currency.value && observed.value.length > 1)
const missing = computed(() =>
  [...new Set(points.value.flatMap((point) => point.valuation?.missing ?? []))].sort(),
)

const chartFormat = useChartFormat()

const netWorthData = computed(() => {
  if (!currency.value) return null
  const withYear = monthsSpanYears(shown.value.map((point) => point.date.slice(0, 7)))
  return netWorthChartData(
    shown.value,
    currency.value,
    t('balance.netWorth'),
    (date) => formatMonth(date.slice(0, 7), locale.value, withYear),
    (date) => formatDate(date, locale.value),
  )
})
const netWorthOption = computed(() =>
  netWorthData.value ? buildLineOption(netWorthData.value, chartFormat.value) : null,
)

function breakdown(title: string) {
  const chartReport = chartResponse.value?.data
  const rows = chartReport ? topRows(titledSectionRows(chartReport, title), BREAKDOWN_LIMIT) : []
  const data = rows.length > 0 ? rowsToChartData(rows) : null
  return { data, option: data ? buildBarOption(data, { ...chartFormat.value, horizontal: true }) : null }
}
const assets = computed(() => breakdown('Assets'))
const liabilities = computed(() => breakdown('Liabilities'))
</script>

<template>
  <div class="page-stack">
    <PageHeader :title="t('balance.title')" :subtitle="t('balance.subtitle')" />

    <FilterCard :active="query" @apply="apply" @reset="reset" @clear="clear">
      <DateField v-model="filters.as_of" :label="t('common.asOf')" />
      <VTextField v-model="filters.depth" type="number" min="1" step="1" :label="t('common.depth')" />
      <VTextField v-model="filters.convert_to" :label="t('common.currency')" />
      <DateField
        v-model="filters.at"
        :label="t('common.valuationDate')"
        :disabled="!filters.convert_to"
      />
      <VSwitch v-model="includeWarnings" :label="t('common.showWarnings')" hide-details />
    </FilterCard>

    <ErrorAlert v-if="error" :error="error" />
    <ErrorAlert v-else-if="chartError" :error="chartError" />
    <ErrorAlert v-if="worth.error.value" :error="worth.error.value" />
    <LoadingBlock v-if="loading && !report" />

    <template v-if="report">
      <SummaryNotice
        :currency="currency"
        :converted="Boolean(summary.explicit.value)"
        :needs-currency="needsCurrency"
        :missing="missing"
      />

      <div v-if="latest && !needsCurrency" class="dashboard-grid">
        <KpiCard
          class="span-4"
          :label="t('balance.netWorth')"
          :amounts="latest.net_worth"
          :change="latest.change"
          :change-label="t('balance.changeLabel')"
          :hint="formatDate(latest.date, locale)"
          :sparkline="amountSeries(shown.map((point) => point.net_worth), currency)"
          :color="FLOW_COLORS.net"
        />
        <KpiCard
          class="span-4"
          :label="t('balance.assets')"
          :amounts="latest.assets"
          :sparkline="amountSeries(shown.map((point) => point.assets), currency)"
          :color="FLOW_COLORS.income"
        />
        <KpiCard
          class="span-4"
          :label="t('balance.liabilities')"
          :amounts="latest.liabilities"
          :sparkline="amountSeries(shown.map((point) => point.liabilities), currency)"
          :color="FLOW_COLORS.expenses"
        />

        <ChartCard
          v-if="netWorthData"
          class="span-6"
          :title="t('balance.netWorthHistory')"
          :hint="t('balance.netWorthHistoryHint')"
          :option="netWorthOption"
          :data="netWorthData"
        />
        <ChartCard
          class="span-6"
          :title="t('balance.assetsBreakdown')"
          :hint="t('balance.breakdownHint')"
          :option="assets.option"
          :data="assets.data"
          :height="horizontalChartHeight(assets.data?.categories.length ?? 0)"
          :loading="chartLoading"
        />
        <ChartCard
          v-if="liabilities.data"
          class="span-6"
          :title="t('balance.liabilitiesBreakdown')"
          :hint="t('balance.breakdownHint')"
          :option="liabilities.option"
          :data="liabilities.data"
          :height="horizontalChartHeight(liabilities.data?.categories.length ?? 0)"
          :loading="chartLoading"
        />
      </div>

      <VCard>
        <VCardItem>
          <VCardTitle>{{ translateReportLabel(t, report.title) }}</VCardTitle>
          <VCardSubtitle>{{ scopeText(report.scope, locale, t('common.asOf')) }}</VCardSubtitle>
        </VCardItem>
        <VCardText>
          <ValuationDetails :valuation="report.valuation" />
          <ReportTable :report="report" />
        </VCardText>
      </VCard>

      <DiagnosticsCard :diagnostics="diagnostics" />
    </template>
  </div>
</template>
