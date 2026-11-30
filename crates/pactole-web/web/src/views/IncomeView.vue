<script setup lang="ts">
import { computed, watch } from 'vue'
import { useI18n } from 'vue-i18n'

import { fetchCashFlow, fetchIncome } from '@/api/client'
import type { IncomeParams } from '@/api/types'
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
import { formatMonth } from '@/i18n/format'
import {
  FLOW_COLORS,
  amountSeries,
  buildBarOption,
  horizontalChartHeight,
  buildCashFlowOption,
  cashFlowChartData,
  rowsToChartData,
  titledSectionRows,
  topRows,
} from '@/utils/charts'
import { observedCommodities, summaryConversion } from '@/utils/currency'
import { dateRangeError, todayIso, yearStartIso } from '@/utils/dates'
import { monthsSpanYears } from '@/utils/expenses'
import { isTrue, optional } from '@/utils/params'
import { savingsRateText, scopeText, summaryChartParams } from '@/utils/report'

const BREAKDOWN_LIMIT = 8

const { t, locale } = useI18n()
const { refreshKey } = useRefresh()

const { filters, applied, query, apply, reset, clear } = useFilters({
  from: yearStartIso(),
  to: todayIso(),
  by: 'account',
  depth: '',
  convert_to: '',
  at: '',
  include_warnings: 'false',
})

const groupingItems = computed(() => [
  { title: t('common.account'), value: 'account' },
  { title: t('common.payee'), value: 'payee' },
  { title: t('common.tag'), value: 'tag' },
])

const includeWarnings = computed({
  get: () => isTrue(filters.include_warnings),
  set: (value: boolean) => {
    filters.include_warnings = value ? 'true' : 'false'
  },
})

const params = computed<IncomeParams>(() => {
  const value = applied.value
  const by = (optional(value.by) ?? 'account') as 'account' | 'payee' | 'tag'
  const result: IncomeParams = {
    from: optional(value.from),
    to: optional(value.to),
  }
  if (by !== 'account') {
    result.by = by
  } else {
    result.depth = optional(value.depth)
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
const dateError = computed(() => dateRangeError(filters.from, filters.to))

const filterCurrency = computed(() => optional(applied.value.convert_to) ?? '')
const summary = useSummaryCurrency(() => filterCurrency.value)
const conversion = computed(() =>
  summaryConversion(summary.explicit.value, filterCurrency.value, optional(applied.value.at) ?? ''),
)

const { main, chartResponse, chartLoading, chartError, run } = useChartReport(
  params,
  (value, signal) => fetchIncome(value, { signal }),
  (value) => summaryChartParams(value, summary.explicit.value),
)
const { data, error, loading } = main

const cashFlow = useAsync((signal) =>
  fetchCashFlow(
    { from: optional(applied.value.from), to: optional(applied.value.to), ...conversion.value },
    { signal },
  ),
)

watch([params, refreshKey, summary.ready, summary.explicit], () => {
  if (dateError.value || !summary.ready.value) return
  void run()
  void cashFlow.run()
}, { immediate: true })

const report = computed(() => data.value?.data ?? null)
const diagnostics = computed(() => data.value?.diagnostics ?? [])

const months = computed(() => cashFlow.data.value?.data.months ?? [])
const totals = computed(() => cashFlow.data.value?.data.totals ?? null)
const observed = computed(() =>
  observedCommodities(totals.value?.income, totals.value?.expenses, totals.value?.net),
)
const currency = computed(() => summary.resolve(observed.value))
const needsCurrency = computed(() => !currency.value && observed.value.length > 1)
const missing = computed(() => cashFlow.data.value?.data.valuation?.missing ?? [])

const chartFormat = useChartFormat()

const cashFlowData = computed(() => {
  if (!currency.value || months.value.length === 0) return null
  const withYear = monthsSpanYears(months.value.map((month) => month.month))
  return cashFlowChartData(
    months.value,
    currency.value,
    { income: t('income.income'), expenses: t('income.expenses'), net: t('income.balance') },
    (value) => formatMonth(value, locale.value, withYear),
    (value) => formatMonth(value, locale.value),
  )
})
const cashFlowOption = computed(() =>
  cashFlowData.value ? buildCashFlowOption(cashFlowData.value, chartFormat.value) : null,
)

function selectMonth(index: number): void {
  const month = months.value[index]
  if (!month) return
  filters.from = month.start
  filters.to = month.end
  apply()
}

const savingsRate = computed(() =>
  savingsRateText(totals.value?.savings_rate, currency.value, locale.value),
)

function breakdown(title: string) {
  const chartReport = chartResponse.value?.data
  const rows = chartReport ? topRows(titledSectionRows(chartReport, title), BREAKDOWN_LIMIT) : []
  const data = rows.length > 0 ? rowsToChartData(rows) : null
  return { data, option: data ? buildBarOption(data, { ...chartFormat.value, horizontal: true }) : null }
}
const sources = computed(() => breakdown('Income'))
const categories = computed(() => breakdown('Expenses'))

const periodHint = computed(() =>
  report.value ? scopeText(report.value.scope, locale.value, t('common.asOf')) : '',
)
</script>

<template>
  <div class="page-stack">
    <PageHeader :title="t('income.title')" :subtitle="t('income.subtitle')" />

    <FilterCard :active="query" @apply="apply" @reset="reset" @clear="clear">
      <DateField v-model="filters.from" :label="t('common.from')" />
      <DateField v-model="filters.to" :label="t('common.to')" :error="Boolean(dateError)" :error-messages="dateError ? t('common.invalidDateRange') : undefined" />
      <VSelect v-model="filters.by" :items="groupingItems" :label="t('common.groupedBy')" />
      <VTextField
        v-model="filters.depth"
        type="number"
        min="1"
        step="1"
        :label="t('common.depth')"
        :disabled="filters.by !== 'account'"
      />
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
    <ErrorAlert v-if="cashFlow.error.value" :error="cashFlow.error.value" />
    <LoadingBlock v-if="loading && !report" />

    <template v-if="report">
      <SummaryNotice
        :currency="currency"
        :converted="Boolean(summary.explicit.value)"
        :needs-currency="needsCurrency"
        :missing="missing"
      />

      <div v-if="totals && !needsCurrency" class="dashboard-grid">
        <KpiCard
          class="span-4"
          :label="t('income.income')"
          :amounts="totals.income"
          :hint="periodHint"
          :sparkline="amountSeries(months.map((month) => month.income), currency)"
          :color="FLOW_COLORS.income"
        />
        <KpiCard
          class="span-4"
          :label="t('income.expenses')"
          :amounts="totals.expenses"
          :hint="periodHint"
          :sparkline="amountSeries(months.map((month) => month.expenses), currency)"
          :color="FLOW_COLORS.expenses"
        />
        <KpiCard
          class="span-4"
          :label="t('income.savings')"
          :amounts="totals.net"
          :hint="savingsRate ? t('income.savingsRate', { rate: savingsRate }) : periodHint"
          :sparkline="amountSeries(months.map((month) => month.net), currency)"
          :color="FLOW_COLORS.net"
        />

        <ChartCard
          v-if="cashFlowData"
          class="span-12"
          :title="t('income.cashFlow')"
          :hint="t('income.cashFlowHint')"
          :option="cashFlowOption"
          :data="cashFlowData"
          @select="selectMonth"
        />
        <ChartCard
          class="span-6"
          :title="t('income.incomeSources')"
          :hint="t('income.breakdownHint')"
          :option="sources.option"
          :data="sources.data"
          :height="horizontalChartHeight(sources.data?.categories.length ?? 0)"
          :loading="chartLoading"
        />
        <ChartCard
          class="span-6"
          :title="t('income.expenseCategories')"
          :hint="t('income.breakdownHint')"
          :option="categories.option"
          :data="categories.data"
          :height="horizontalChartHeight(categories.data?.categories.length ?? 0)"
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
