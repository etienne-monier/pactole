import type { Amount, Report, ReportScope } from '@/api/types'
import { formatDate, formatDecimal } from '@/i18n/format'
import { amountNumber } from '@/utils/charts'

/** Renders a report scope as a human-readable, locale-aware label. */
export function scopeText(scope: ReportScope, locale: string, asOf: string): string {
  if (scope.kind === 'as_of') {
    return `${asOf} ${formatDate(scope.date, locale)}`
  }
  return `${formatDate(scope.start, locale)} – ${formatDate(scope.end, locale)}`
}

/** Returns a section subtotal, preferring a stable position over presentation titles. */
export function sectionAmounts(report: Report, index: number): Report['totals']
export function sectionAmounts(report: Report, title: string, fallbackIndex: number): Report['totals']
export function sectionAmounts(report: Report, selector: number | string, fallbackIndex = 0) {
  if (typeof selector === 'number') {
    return report.sections[selector]?.subtotal ?? []
  }
  return report.sections.find((section) => section.title === selector)?.subtotal ??
    report.sections[fallbackIndex]?.subtotal ?? []
}

/** Account depth the charts use when the table shows every account level. */
export const CHART_DEPTH = '2'

/**
 * Returns the request a chart needs on top of the table's, or `null` when the
 * table's response can be charted as is.
 *
 * Without a depth, the account grouping returns one cumulative line per
 * account level, so charting it would count the same amounts several times.
 * Charts then use a separate request at a fixed depth, whose lines never
 * overlap.
 */
export function chartDepthParams<P extends { by?: string; depth?: string }>(
  params: P,
  depth: string = CHART_DEPTH,
): P | null {
  if (params.by !== undefined || params.depth !== undefined) {
    return null
  }
  return { ...params, depth }
}

/**
 * Builds the chart request of a report page: a fixed depth when the table
 * shows every level, and the summary currency when the filters set none.
 */
export function summaryChartParams<
  P extends { by?: string; depth?: string; convert_to?: string },
>(params: P, summaryCurrency: string): P | null {
  const leveled = chartDepthParams(params)
  const converted = !params.convert_to && summaryCurrency !== ''
  if (!leveled && !converted) {
    return null
  }
  return { ...(leveled ?? params), ...(converted ? { convert_to: summaryCurrency } : {}) }
}

/** Formats the savings rate of a commodity as a percentage, or `null` when absent. */
export function savingsRateText(
  rates: readonly Amount[] | null | undefined,
  commodity: string,
  locale: string,
): string | null {
  const rate = amountNumber(rates, commodity)
  return rate === undefined ? null : `${formatDecimal(rate, locale, undefined, false)} %`
}
