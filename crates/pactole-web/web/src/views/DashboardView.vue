<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'

import {
  fetchBalanceSeries,
  fetchCashFlow,
  fetchDailyFlow,
  fetchExpenses,
  fetchNetWorth,
  fetchRegister,
  fetchSettings,
} from '@/api/client'
import type { Amount, RegisterEntry } from '@/api/types'
import ActivityCalendar from '@/components/ActivityCalendar.vue'
import AmountText from '@/components/AmountText.vue'
import ChartCard from '@/components/ChartCard.vue'
import DayDetailDialog from '@/components/DayDetailDialog.vue'
import ErrorAlert from '@/components/ErrorAlert.vue'
import KpiCard from '@/components/KpiCard.vue'
import LoadingBlock from '@/components/LoadingBlock.vue'
import PageHeader from '@/components/PageHeader.vue'
import Sparkline from '@/components/Sparkline.vue'
import { useAsync } from '@/composables/useAsync'
import { useRefresh } from '@/composables/useRefresh'
import { chartNumber, formatDate, formatDecimal, formatMonth } from '@/i18n/format'
import {
  FLOW_COLORS,
  amountNumber,
  buildBarOption,
  buildCashFlowOption,
  buildLineOption,
  cashFlowChartData,
  mainSectionRows,
  netWorthChartData,
  rowsToChartData,
  topRows,
} from '@/utils/charts'
import { observedCommodities, resolveCurrency } from '@/utils/currency'
import { isoDate, monthEnds, monthRange, todayIso } from '@/utils/dates'

const RECENT_DAYS = 90
const RECENT_LIMIT = 10

const { t, locale } = useI18n()
const { refreshKey } = useRefresh()
const route = useRoute()
const router = useRouter()

const today = todayIso()
const period = monthRange(12)
// One more month end than displayed, so the first displayed month has a change.
const worthDates = monthEnds(13)
const historyDates = monthEnds(12)
const recentFrom = isoDate(new Date(Date.now() - RECENT_DAYS * 86_400_000))

const selectedMonth = ref<'current' | 'previous'>('current')
const calendarPanel = ref<number[]>([])
const selectedDate = ref<string | null>(null)
const dayDialog = ref(false)

// --- Currency ------------------------------------------------------------

const settings = useAsync((signal) => fetchSettings({ signal }))
const discovery = useAsync((signal) =>
  Promise.all([
    fetchCashFlow({ from: period.from, to: period.to }, { signal }),
    fetchNetWorth([today], {}, { signal }),
  ]),
)

const chosenCurrency = computed(() =>
  typeof route.query.currency === 'string' ? route.query.currency : '',
)
const configuredCurrency = computed(() => settings.data.value?.data.reporting_currency ?? '')
const commodities = computed(() => {
  const [flow, worth] = discovery.data.value ?? []
  const point = worth?.data.points[0]
  return observedCommodities(
    flow?.data.totals.income,
    flow?.data.totals.expenses,
    point?.assets,
    point?.liabilities,
  )
})
const currency = computed(() =>
  resolveCurrency(chosenCurrency.value, configuredCurrency.value, commodities.value),
)
// Amounts are converted only into an explicitly requested commodity; a
// single-commodity ledger needs no conversion.
const explicitCurrency = computed(() => chosenCurrency.value || configuredCurrency.value)
const settingsReady = computed(() => settings.data.value !== null || settings.error.value !== null)

function conversion(): { convert_to?: string } {
  return explicitCurrency.value ? { convert_to: explicitCurrency.value } : {}
}

function chooseCurrency(value: string | null): void {
  void router.replace({ query: { ...route.query, currency: value || undefined } })
}

const currencyItems = computed(() => {
  const items = new Set(commodities.value)
  if (currency.value) items.add(currency.value)
  return [...items].sort()
})

// --- Data ------------------------------------------------------------------

const summary = useAsync((signal) =>
  Promise.all([
    fetchCashFlow({ from: period.from, to: period.to, ...conversion() }, { signal }),
    fetchNetWorth(worthDates, conversion(), { signal }),
    fetchBalanceSeries(historyDates, { depth: '2', ...conversion() }, { signal }),
  ]),
)

const months = computed(() => summary.data.value?.[0].data.months ?? [])
const worthPoints = computed(() => summary.data.value?.[1].data.points ?? [])
const historyPoints = computed(() => summary.data.value?.[2].points ?? [])

const monthOffset = computed(() => (selectedMonth.value === 'current' ? 1 : 2))
const month = computed(() => months.value[months.value.length - monthOffset.value] ?? null)
const worth = computed(() => worthPoints.value[worthPoints.value.length - monthOffset.value] ?? null)

const monthDetail = useAsync(async (signal) => {
  const current = month.value
  if (!current) return null
  const range = { from: current.start, to: current.end, ...conversion() }
  const [categories, payees] = await Promise.all([
    fetchExpenses({ ...range, depth: '2' }, { signal }),
    fetchExpenses({ ...range, by: 'payee' }, { signal }),
  ])
  return { categories, payees }
})

const recent = useAsync(async (signal) => {
  const roots = settings.data.value?.data.classification.assets ?? []
  const responses = await Promise.all(
    roots.map((account) => fetchRegister({ account, from: recentFrom }, { signal })),
  )
  return responses
    .flatMap((response) => response.data.entries)
    .sort((left, right) => right.date.localeCompare(left.date))
    .slice(0, RECENT_LIMIT)
})

const daily = useAsync((signal) =>
  fetchDailyFlow({ from: period.from, to: period.to, ...conversion() }, { signal }),
)

watch(refreshKey, () => {
  void settings.run()
  void discovery.run()
}, { immediate: true })

watch([refreshKey, settingsReady, explicitCurrency], () => {
  if (!settingsReady.value) return
  void summary.run()
  void recent.run()
  if (calendarPanel.value.length > 0) void daily.run()
}, { immediate: true })

watch([month, explicitCurrency], () => void monthDetail.run())

watch(calendarPanel, (open) => {
  if (open.length > 0 && !daily.data.value) void daily.run()
})

// --- Presentation ----------------------------------------------------------

const missingConversions = computed(() => {
  const missing = new Set<string>()
  for (const commodity of summary.data.value?.[0].data.valuation?.missing ?? []) missing.add(commodity)
  for (const commodity of worth.value?.valuation?.missing ?? []) missing.add(commodity)
  return [...missing].sort()
})

const monthLabel = computed(() => (month.value ? formatMonth(month.value.month, locale.value) : ''))

function series(values: readonly (readonly Amount[] | null | undefined)[]): (number | null)[] {
  return values.map((amounts) => {
    const number = amountNumber(amounts, currency.value)
    return number === undefined ? null : chartNumber(number)
  })
}

const savingsRate = computed(() => {
  const rate = amountNumber(month.value?.savings_rate, currency.value)
  return rate === undefined ? null : `${formatDecimal(rate, locale.value, undefined, false)} %`
})

const chartFormat = computed(() => ({
  format: (value: string) => formatDecimal(value, locale.value),
}))

const cashFlowData = computed(() =>
  currency.value
    ? cashFlowChartData(
        months.value,
        currency.value,
        {
          income: t('dashboard.income'),
          expenses: t('dashboard.expenses'),
          net: t('dashboard.balance'),
        },
        (value) => formatMonth(value, locale.value, false),
        (value) => formatMonth(value, locale.value),
      )
    : null,
)
const cashFlowOption = computed(() =>
  cashFlowData.value ? buildCashFlowOption(cashFlowData.value, chartFormat.value) : null,
)

function openMonth(index: number): void {
  const selected = months.value[index]
  if (!selected) return
  void router.push({
    name: 'expenses',
    query: { from: selected.start, to: selected.end, ...conversion() },
  })
}

const netWorthData = computed(() =>
  currency.value
    ? netWorthChartData(
        worthPoints.value.slice(1),
        currency.value,
        t('dashboard.netWorth'),
        (date) => formatMonth(date.slice(0, 7), locale.value, false),
        (date) => formatDate(date, locale.value),
      )
    : null,
)
const netWorthOption = computed(() =>
  netWorthData.value ? buildLineOption(netWorthData.value, chartFormat.value) : null,
)

const categoryData = computed(() => {
  const report = monthDetail.data.value?.categories.data.current
  return report ? rowsToChartData(topRows(mainSectionRows(report), 8)) : null
})
const categoryOption = computed(() =>
  categoryData.value
    ? buildBarOption(categoryData.value, { ...chartFormat.value, horizontal: true })
    : null,
)

const payees = computed(() => {
  const report = monthDetail.data.value?.payees.data.current
  return report ? topRows(mainSectionRows(report), 5) : []
})

const accounts = computed(() => {
  const points = historyPoints.value
  const last = points[points.length - 1]?.response.data
  const assets = last?.sections.find((section) => section.title === 'Assets')
  return (assets?.lines ?? []).map((line) => ({
    label: line.label,
    amounts: line.amounts,
    sparkline: series(
      points.map(
        (point) =>
          point.response.data.sections
            .find((section) => section.title === 'Assets')
            ?.lines.find((candidate) => candidate.label === line.label)?.amounts,
      ),
    ),
  }))
})

const recentEntries = computed<RegisterEntry[]>(() => recent.data.value ?? [])

function openDay(date: string): void {
  selectedDate.value = date
  dayDialog.value = true
}
</script>

<template>
  <div class="page-stack">
    <PageHeader
      :title="t('dashboard.title')"
      :subtitle="t('dashboard.subtitle', { date: formatDate(today, locale) })"
    >
      <template #actions>
        <VBtnToggle
          v-model="selectedMonth"
          mandatory
          density="comfortable"
          variant="outlined"
          color="primary"
          divided
        >
          <VBtn value="current">{{ t('dashboard.currentMonth') }}</VBtn>
          <VBtn value="previous">{{ t('dashboard.previousMonth') }}</VBtn>
        </VBtnToggle>
        <VSelect
          v-if="currencyItems.length > 0"
          :model-value="currency || null"
          :items="currencyItems"
          :label="t('common.commodity')"
          class="currency-select"
          @update:model-value="chooseCurrency"
        />
      </template>
    </PageHeader>

    <ErrorAlert v-if="settings.error.value" :error="settings.error.value" />
    <ErrorAlert v-if="summary.error.value" :error="summary.error.value" />
    <VAlert v-if="!currency && commodities.length > 1" type="info" variant="tonal">
      {{ t('dashboard.currencyPrompt') }}
    </VAlert>
    <VAlert v-if="missingConversions.length > 0" type="warning" variant="tonal" density="compact">
      {{ t('dashboard.conversionMissing', { commodities: missingConversions.join(', ') }) }}
    </VAlert>
    <LoadingBlock v-if="summary.loading.value && !summary.data.value" />

    <div v-if="summary.data.value" class="dashboard-grid">
      <KpiCard
        class="span-3"
        :label="t('dashboard.netWorth')"
        :amounts="worth?.net_worth ?? []"
        :change="worth?.change ?? null"
        :change-label="t('dashboard.changeLabel')"
        :hint="worth ? formatDate(worth.date, locale) : undefined"
        :sparkline="series(worthPoints.slice(1).map((point) => point.net_worth))"
        :color="FLOW_COLORS.net"
      />
      <KpiCard
        class="span-3"
        :label="t('dashboard.income')"
        :amounts="month?.income ?? []"
        :hint="monthLabel"
        :sparkline="series(months.map((value) => value.income))"
        :color="FLOW_COLORS.income"
      />
      <KpiCard
        class="span-3"
        :label="t('dashboard.expenses')"
        :amounts="month?.expenses ?? []"
        :hint="monthLabel"
        :sparkline="series(months.map((value) => value.expenses))"
        :color="FLOW_COLORS.expenses"
      />
      <KpiCard
        class="span-3"
        :label="t('dashboard.savings')"
        :amounts="month?.net ?? []"
        :hint="savingsRate ? t('dashboard.savingsRate', { rate: savingsRate }) : monthLabel"
        :sparkline="series(months.map((value) => value.net))"
        :color="FLOW_COLORS.net"
      />

      <ChartCard
        v-if="cashFlowData"
        class="span-12"
        :title="t('dashboard.cashFlow')"
        :hint="t('dashboard.cashFlowHint')"
        :option="cashFlowOption"
        :data="cashFlowData"
        @select="openMonth"
      />

      <ChartCard
        v-if="netWorthData"
        class="span-6"
        :title="t('dashboard.netWorthHistory')"
        :hint="t('dashboard.netWorthHistoryHint')"
        :option="netWorthOption"
        :data="netWorthData"
      />
      <ChartCard
        class="span-6"
        :title="t('dashboard.categories')"
        :hint="t('dashboard.categoriesHint', { month: monthLabel })"
        :option="categoryOption"
        :data="categoryData"
        :loading="monthDetail.loading.value"
      />

      <VCard class="span-4">
        <VCardItem>
          <VCardTitle>{{ t('dashboard.payees') }}</VCardTitle>
          <VCardSubtitle>{{ monthLabel }}</VCardSubtitle>
        </VCardItem>
        <VList density="compact">
          <VListItem v-for="payee in payees" :key="payee.label" :title="payee.label">
            <template #append><AmountText :amounts="payee.amounts" /></template>
          </VListItem>
          <VListItem v-if="payees.length === 0" :title="t('common.noData')" />
        </VList>
      </VCard>

      <VCard class="span-4">
        <VCardItem>
          <VCardTitle>{{ t('dashboard.accounts') }}</VCardTitle>
          <VCardSubtitle>{{ t('dashboard.accountsHint') }}</VCardSubtitle>
        </VCardItem>
        <VList density="compact">
          <VListItem v-for="account in accounts" :key="account.label">
            <VListItemTitle class="account-row">
              <span class="account-name">{{ account.label }}</span>
              <AmountText :amounts="account.amounts" />
            </VListItemTitle>
            <Sparkline :values="account.sparkline" :color="FLOW_COLORS.net" />
          </VListItem>
          <VListItem v-if="accounts.length === 0" :title="t('common.noData')" />
        </VList>
      </VCard>

      <VCard class="span-4">
        <VCardItem>
          <VCardTitle>{{ t('dashboard.recent') }}</VCardTitle>
          <VCardSubtitle>{{ t('dashboard.recentHint') }}</VCardSubtitle>
        </VCardItem>
        <VList density="compact">
          <VListItem
            v-for="(entry, index) in recentEntries"
            :key="`${entry.date}-${entry.account}-${index}`"
            :title="entry.payee || entry.narration || '—'"
            :subtitle="`${formatDate(entry.date, locale)} · ${entry.account}`"
          >
            <template #append>
              <AmountText :amounts="entry.amount ? [entry.amount] : []" />
            </template>
          </VListItem>
          <VListItem v-if="recentEntries.length === 0" :title="t('common.noData')" />
        </VList>
      </VCard>

      <VExpansionPanels v-if="currency" v-model="calendarPanel" multiple class="span-12">
        <VExpansionPanel :value="0">
          <VExpansionPanelTitle>
            <div>
              <div class="text-subtitle-1 font-weight-medium">{{ t('dashboard.activityCalendar') }}</div>
              <div class="text-caption text-medium-emphasis">{{ t('dashboard.activityCalendarHint') }}</div>
            </div>
          </VExpansionPanelTitle>
          <VExpansionPanelText>
            <ErrorAlert v-if="daily.error.value" :error="daily.error.value" />
            <LoadingBlock v-else-if="!daily.data.value" />
            <ActivityCalendar
              v-else
              :days="daily.data.value.data.days"
              :commodity="currency"
              :from="period.from"
              :to="period.to"
              @select="openDay"
            />
          </VExpansionPanelText>
        </VExpansionPanel>
      </VExpansionPanels>
    </div>

    <DayDetailDialog
      v-model="dayDialog"
      :date="selectedDate"
      :currency="explicitCurrency || undefined"
    />
  </div>
</template>

<style scoped>
.currency-select {
  min-width: 120px;
}
.dashboard-grid {
  display: grid;
  grid-template-columns: repeat(12, minmax(0, 1fr));
  gap: 16px;
}
.span-3 {
  grid-column: span 3;
}
.span-4 {
  grid-column: span 4;
}
.span-6 {
  grid-column: span 6;
}
.span-12 {
  grid-column: span 12;
}
.account-row {
  display: flex;
  justify-content: space-between;
  gap: 0.5rem;
}
.account-name {
  overflow: hidden;
  text-overflow: ellipsis;
}
@media (max-width: 1280px) {
  .span-3 {
    grid-column: span 6;
  }
  .span-4 {
    grid-column: span 6;
  }
}
@media (max-width: 960px) {
  .span-4,
  .span-6 {
    grid-column: span 12;
  }
}
@media (max-width: 600px) {
  .span-3 {
    grid-column: span 12;
  }
}
</style>
