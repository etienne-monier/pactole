import type { EChartsOption } from 'echarts'

import type { Amount, ComparisonReport, MonthFlow, NetWorthPoint, Report } from '@/api/types'
import { chartNumber } from '@/i18n/format'

/** One chart series. `exact` keeps the decimal strings used in tooltips. */
export interface ChartSeries {
  name: string
  commodity?: string
  values: (number | null)[]
  exact: string[]
}

/** Chart-ready data: categories on the x axis, one series per commodity. */
export interface ChartData {
  categories: string[]
  tooltipCategories?: string[]
  series: ChartSeries[]
}

/** One row of a report or comparison, reduced to what a chart needs. */
export interface ChartRow {
  label: string
  amounts: Amount[]
}

/** One point of the balance history. */
export interface HistoryPoint {
  date: string
  report: Report
}

/** Formatting options shared by the chart builders. */
export interface ChartOptions {
  format: (value: string, commodity?: string) => string
  /** Compact tick formatter of the value axis; defaults to `format`. */
  axisFormat?: (value: string, commodity?: string) => string
  /** Small screens: no rotated labels, truncated category labels, tighter margins. */
  compact?: boolean
  /** Privacy mode: tooltips do not reveal amounts. */
  hideAmounts?: boolean
  /** Draws bar charts horizontally, categories on the vertical axis. */
  horizontal?: boolean
}

function amountFor(amounts: readonly Amount[], commodity: string): Amount | undefined {
  return amounts.find((amount) => amount.commodity === commodity)
}

function commoditiesOf(rows: readonly ChartRow[]): string[] {
  const commodities: string[] = []
  for (const row of rows) {
    for (const amount of row.amounts) {
      if (!commodities.includes(amount.commodity)) {
        commodities.push(amount.commodity)
      }
    }
  }
  return commodities
}

/** Turns report rows into one series per commodity, without any aggregation. */
export function rowsToChartData(
  rows: readonly ChartRow[],
  categoryLabel: (label: string) => string = (label) => label,
): ChartData {
  const commodities = commoditiesOf(rows)
  return {
    categories: rows.map((row) => categoryLabel(row.label)),
    series: commodities.map((commodity) => ({
      name: commodity,
      commodity,
      values: rows.map((row) => {
        const amount = amountFor(row.amounts, commodity)
        return amount ? chartNumber(amount.number) : null
      }),
      exact: rows.map((row) => amountFor(row.amounts, commodity)?.number ?? ''),
    })),
  }
}

/** Builds the section-subtotal rows of a report. */
export function sectionRows(
  report: Report,
  sectionLabel: (label: string) => string = (label) => label,
): ChartRow[] {
  return report.sections.map((section) => ({
    label: sectionLabel(section.title ?? report.title),
    amounts: section.subtotal,
  }))
}

/** Builds the line rows of the first (main) section of a report. */
export function mainSectionRows(report: Report): ChartRow[] {
  return (report.sections[0]?.lines ?? []).map((line) => ({
    label: line.label,
    amounts: line.amounts,
  }))
}

/** Builds the rows of a named section, matched by title. */
export function titledSectionRows(report: Report, title: string): ChartRow[] {
  const section = report.sections.find((candidate) => candidate.title === title)
  if (!section) {
    return []
  }
  return section.lines.map((line) => ({ label: line.label, amounts: line.amounts }))
}

/** Keeps the `limit` rows with the largest absolute value, for readability. */
export function topRows(rows: readonly ChartRow[], limit: number): ChartRow[] {
  const score = (row: ChartRow): number =>
    row.amounts.reduce((best, amount) => {
      const value = Math.abs(chartNumber(amount.number) ?? 0)
      return Math.max(best, value)
    }, 0)
  return [...rows].sort((left, right) => score(right) - score(left)).slice(0, limit)
}

/**
 * Builds the balance-history series.
 *
 * Each section contributes one series per commodity. Values are the server's
 * section subtotals: the client never subtracts or aggregates them.
 */
export function historyChartData(
  points: readonly HistoryPoint[],
  categoryLabel: (date: string) => string,
  tooltipCategoryLabel: (date: string) => string = (date) => date,
  sectionLabel: (label: string) => string = (label) => label,
): ChartData {
  const titles: string[] = []
  for (const point of points) {
    for (const section of point.report.sections) {
      const title = sectionLabel(section.title ?? point.report.title)
      if (!titles.includes(title)) {
        titles.push(title)
      }
    }
  }

  const series: ChartSeries[] = []
  for (const title of titles) {
    const commodities: string[] = []
    for (const point of points) {
      const section = point.report.sections.find(
        (candidate) => sectionLabel(candidate.title ?? point.report.title) === title,
      )
      for (const amount of section?.subtotal ?? []) {
        if (!commodities.includes(amount.commodity)) {
          commodities.push(amount.commodity)
        }
      }
    }
    for (const commodity of commodities) {
        series.push({
          name: `${title} · ${commodity}`,
          commodity,
        values: points.map((point) => {
          const section = point.report.sections.find(
            (candidate) => sectionLabel(candidate.title ?? point.report.title) === title,
          )
          const amount = amountFor(section?.subtotal ?? [], commodity)
          return amount ? chartNumber(amount.number) : null
        }),
        exact: points.map((point) => {
          const section = point.report.sections.find(
            (candidate) => sectionLabel(candidate.title ?? point.report.title) === title,
          )
          return amountFor(section?.subtotal ?? [], commodity)?.number ?? ''
        }),
      })
    }
  }

  return {
    categories: points.map((point) => categoryLabel(point.date)),
    tooltipCategories: points.map((point) => tooltipCategoryLabel(point.date)),
    series,
  }
}

/**
 * Builds the comparison series: one current and one previous series per
 * commodity. Values come straight from the comparison lines.
 */
export function comparisonChartData(
  comparison: ComparisonReport,
  labels: { current: string; previous: string },
  sectionLabel: (label: string) => string = (label) => label,
): ChartData {
  const categories: string[] = []
  const commodities: string[] = []
  const values = new Map<string, Map<string, { current: string; previous: string }>>()

  for (const line of comparison.lines) {
    const category = line.section ? `${sectionLabel(line.section)} · ${line.label}` : line.label
    if (!categories.includes(category)) {
      categories.push(category)
    }
    if (!commodities.includes(line.commodity)) {
      commodities.push(line.commodity)
    }
    if (!values.has(category)) {
      values.set(category, new Map())
    }
    values.get(category)?.set(line.commodity, {
      current: line.current,
      previous: line.previous,
    })
  }

  const series: ChartSeries[] = []
  for (const commodity of commodities) {
    for (const [period, label] of [
      ['current', labels.current],
      ['previous', labels.previous],
    ] as const) {
      series.push({
        name: `${label} · ${commodity}`,
        commodity,
        values: categories.map((category) => {
          const value = values.get(category)?.get(commodity)
          return value ? chartNumber(value[period]) : null
        }),
        exact: categories.map((category) => values.get(category)?.get(commodity)?.[period] ?? ''),
      })
    }
  }

  return { categories, series }
}

/** Returns whether a chart has at least one drawable value. */
export function hasChartData(data: ChartData | null): boolean {
  return Boolean(
    data &&
      data.categories.length > 0 &&
      data.series.some((series) => series.values.some((value) => value !== null)),
  )
}

/** Tooltip settings shared by every chart: confined to the chart, rendered outside clipping cards. */
export function chartTooltipBase() {
  return {
    confine: true,
    appendTo: 'body',
    className: 'pactole-chart-tooltip',
  } as const
}

/** Escapes text interpolated into ECharts HTML tooltips. */
export function escapeHtml(value: string): string {
  return value
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
    .replaceAll("'", '&#39;')
}

/** Replaces amounts in tooltips while the privacy mode is on. */
export const HIDDEN_AMOUNT = '•••'

interface TooltipItem {
  axisValueLabel?: string
  dataIndex?: number
  name?: string
  seriesName?: string
  marker?: string
  data?: { value?: number | null; exact?: string; commodity?: string }
}

function tooltipFormatter(options: ChartOptions, tooltipCategories?: readonly string[]) {
  return (params: unknown): string => {
    const items = (Array.isArray(params) ? params : [params]) as TooltipItem[]
    const index = items[0]?.dataIndex
    const title = (index !== undefined ? tooltipCategories?.[index] : undefined) ?? items[0]?.axisValueLabel ?? items[0]?.name ?? ''
    const lines = items.map((item) => {
      const exact = item.data?.exact
      const rendered =
        exact !== undefined && exact !== ''
          ? options.format(exact, item.data?.commodity)
          : item.data?.value === null || item.data?.value === undefined
            ? '—'
            : options.format(String(item.data.value), item.data?.commodity)
      return `${item.marker ?? ''}${escapeHtml(item.seriesName ?? '')}: ${escapeHtml(options.hideAmounts ? HIDDEN_AMOUNT : rendered)}`
    })
    return [escapeHtml(title), ...lines].join('<br/>')
  }
}

function categoryAxis(data: ChartData, options: ChartOptions) {
  return {
    type: 'category' as const,
    data: data.categories,
    axisLabel: {
      interval: 0,
      hideOverlap: true,
      rotate: !options.compact && data.categories.length > 6 ? 30 : 0,
      ...(options.compact ? { fontSize: 11, width: 84, overflow: 'truncate' as const } : {}),
    },
  }
}

/** Grid margins of the cartesian charts. */
function grid(data: ChartData, options: ChartOptions) {
  return {
    left: options.compact ? 0 : 8,
    right: options.compact ? 8 : 16,
    top: data.series.length > 1 ? 48 : 16,
    bottom: 8,
    containLabel: true,
  }
}

/** Height of a horizontal bar chart: one band per row. */
export function horizontalChartHeight(rows: number): number {
  return Math.max(160, rows * 32 + 48)
}

function valueAxis(data: ChartData, options: ChartOptions) {
  const commodities = [...new Set(data.series.map((series) => series.commodity).filter(Boolean))]
  const commodity = commodities.length === 1 ? commodities[0] : undefined
  return {
    type: 'value' as const,
    axisLabel: {
      formatter: (value: number) => (options.axisFormat ?? options.format)(String(value), commodity),
      ...(options.compact ? { fontSize: 11 } : {}),
    },
  }
}

function legend(data: ChartData) {
  return data.series.length > 1 ? { type: 'scroll' as const, top: 0 } : undefined
}

/** Builds a bar chart option. Tooltips and axes keep exact decimal strings. */
export function buildBarOption(data: ChartData, options: ChartOptions): EChartsOption {
  const categories = categoryAxis(data, options)
  const values = valueAxis(data, options)
  return {
    aria: { enabled: true },
    animation: false,
    grid: grid(data, options),
    legend: legend(data),
    tooltip: {
      ...chartTooltipBase(),
      trigger: 'axis',
      axisPointer: { type: 'shadow' },
      formatter: tooltipFormatter(options, data.tooltipCategories),
    },
    // A horizontal chart lists long labels (accounts, payees) without
    // rotating them, the first row at the top.
    xAxis: options.horizontal ? values : categories,
    yAxis: options.horizontal
      ? { ...categories, inverse: true, axisLabel: { ...categories.axisLabel, rotate: 0 } }
      : values,
    series: data.series.map((series) => ({
      name: series.name,
      type: 'bar' as const,
      barMaxWidth: 32,
      data: series.values.map((value, index) => ({
        value,
        exact: series.exact[index] ?? '',
        commodity: series.commodity,
      })),
    })),
  }
}

/** Builds a line chart option. */
export function buildLineOption(data: ChartData, options: ChartOptions): EChartsOption {
  return {
    aria: { enabled: true },
    animation: false,
    grid: grid(data, options),
    legend: legend(data),
    tooltip: {
      ...chartTooltipBase(),
      trigger: 'axis',
      formatter: tooltipFormatter(options, data.tooltipCategories),
    },
    xAxis: categoryAxis(data, options),
    yAxis: valueAxis(data, options),
    series: data.series.map((series) => ({
      name: series.name,
      type: 'line' as const,
      showSymbol: true,
      symbolSize: 6,
      connectNulls: false,
      data: series.values.map((value, index) => ({
        value,
        exact: series.exact[index] ?? '',
        commodity: series.commodity,
      })),
    })),
  }
}

/** Returns the exact amount of one commodity, if present. */
export function amountNumber(amounts: readonly Amount[] | null | undefined, commodity: string): string | undefined {
  return amounts?.find((amount) => amount.commodity === commodity)?.number
}

/** Converts a list of per-commodity amounts to chart values for one commodity. */
export function amountSeries(
  values: readonly (readonly Amount[] | null | undefined)[],
  commodity: string,
): (number | null)[] {
  return values.map((amounts) => {
    const number = amountNumber(amounts, commodity)
    return number === undefined ? null : chartNumber(number)
  })
}

/** Colors of the cash-flow series, shared by the dashboard and the reports. */
export const FLOW_COLORS = {
  income: '#2e7d32',
  expenses: '#c62828',
  net: '#3d5afe',
} as const

/** Labels of the three cash-flow series. */
export interface CashFlowLabels {
  income: string
  expenses: string
  net: string
}

/**
 * Builds the cash-flow series of one commodity: income, expenses (both
 * positive) and net result per month. Months without a value are drawn as
 * zero; their exact value stays empty.
 */
export function cashFlowChartData(
  months: readonly MonthFlow[],
  commodity: string,
  labels: CashFlowLabels,
  monthLabel: (month: string) => string,
  tooltipMonthLabel: (month: string) => string = monthLabel,
): ChartData {
  const keys = ['income', 'expenses', 'net'] as const
  return {
    categories: months.map((month) => monthLabel(month.month)),
    tooltipCategories: months.map((month) => tooltipMonthLabel(month.month)),
    series: keys.map((key) => ({
      name: labels[key],
      commodity,
      values: months.map((month) => chartNumber(amountNumber(month[key], commodity) ?? '0')),
      exact: months.map((month) => amountNumber(month[key], commodity) ?? '0'),
    })),
  }
}

/**
 * Builds the cash-flow chart: income bars above the axis, expense bars below
 * it, and the net result as a line. Expenses are negated for the geometry
 * only; tooltips keep their exact, positive amounts.
 */
export function buildCashFlowOption(data: ChartData, options: ChartOptions): EChartsOption {
  const [income, expenses, net] = data.series
  const point = (series: ChartSeries | undefined, sign: 1 | -1) =>
    (series?.values ?? []).map((value, index) => ({
      value: value === null ? null : sign * value,
      exact: series?.exact[index] ?? '',
      commodity: series?.commodity,
    }))
  return {
    aria: { enabled: true },
    animation: false,
    color: [FLOW_COLORS.income, FLOW_COLORS.expenses, FLOW_COLORS.net],
    grid: { ...grid(data, options), top: 48 },
    legend: legend(data),
    tooltip: {
      ...chartTooltipBase(),
      trigger: 'axis',
      axisPointer: { type: 'shadow' },
      formatter: tooltipFormatter(options, data.tooltipCategories),
    },
    xAxis: categoryAxis(data, options),
    // Expenses are drawn below the axis but remain positive amounts.
    yAxis: {
      type: 'value',
      axisLabel: {
        formatter: (value: number) =>
          (options.axisFormat ?? options.format)(String(Math.abs(value)), income?.commodity),
        ...(options.compact ? { fontSize: 11 } : {}),
      },
    },
    series: [
      { name: income?.name, type: 'bar', stack: 'flow', barMaxWidth: 32, data: point(income, 1) },
      { name: expenses?.name, type: 'bar', stack: 'flow', barMaxWidth: 32, data: point(expenses, -1) },
      { name: net?.name, type: 'line', symbolSize: 6, data: point(net, 1) },
    ],
  }
}

/** Builds the net-worth series of one commodity, one point per date. */
export function netWorthChartData(
  points: readonly NetWorthPoint[],
  commodity: string,
  name: string,
  dateLabel: (date: string) => string,
  tooltipDateLabel: (date: string) => string = dateLabel,
): ChartData {
  return {
    categories: points.map((point) => dateLabel(point.date)),
    tooltipCategories: points.map((point) => tooltipDateLabel(point.date)),
    series: [
      {
        name,
        commodity,
        values: points.map((point) => chartNumber(amountNumber(point.net_worth, commodity) ?? '0')),
        exact: points.map((point) => amountNumber(point.net_worth, commodity) ?? '0'),
      },
    ],
  }
}

/** Builds a minimal line, without axes nor tooltip, for a key figure. */
export function buildSparklineOption(values: readonly (number | null)[], color: string): EChartsOption {
  return {
    animation: false,
    grid: { left: 2, right: 2, top: 4, bottom: 4 },
    xAxis: { type: 'category', show: false, boundaryGap: false, data: values.map((_, index) => index) },
    yAxis: { type: 'value', show: false, scale: true },
    tooltip: { show: false },
    series: [
      {
        type: 'line',
        data: [...values],
        showSymbol: false,
        smooth: true,
        lineStyle: { width: 2, color },
        areaStyle: { color, opacity: 0.12 },
      },
    ],
  }
}
