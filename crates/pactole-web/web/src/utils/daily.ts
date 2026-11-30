import type { DailyFlowDay } from '@/api/types'

/** Returns the amount for a commodity, defaulting to zero. */
export function dailyAmount(day: DailyFlowDay, key: 'income' | 'expenses' | 'net', commodity: string): string {
  return day[key].find((amount) => amount.commodity === commodity)?.number ?? '0'
}

/** Produces ECharts calendar points for every day in an inclusive range. */
export function calendarPoints(
  days: readonly DailyFlowDay[],
  key: 'income' | 'expenses' | 'net',
  commodity: string,
  from: string,
  to: string,
) {
  const values = new Map(days.map((day) => [day.date, dailyAmount(day, key, commodity)]))
  const result: [string, string][] = []
  const cursor = new Date(`${from}T00:00:00Z`)
  const end = new Date(`${to}T00:00:00Z`)
  while (cursor <= end) {
    const date = cursor.toISOString().slice(0, 10)
    result.push([date, values.get(date) ?? '0'])
    cursor.setUTCDate(cursor.getUTCDate() + 1)
  }
  return result
}

/**
 * Returns the quartile thresholds of the positive values, ascending and
 * unique, used to color the calendar by intensity. Quartiles keep a few
 * exceptional days (rent, holidays) from making every other day look empty.
 * The values only drive colors: they are never displayed.
 */
export function intensityThresholds(values: readonly number[]): number[] {
  const positive = values.filter((value) => value > 0).sort((left, right) => left - right)
  if (positive.length === 0) return []
  const quantile = (ratio: number) =>
    positive[Math.min(positive.length - 1, Math.floor(ratio * positive.length))] ?? 0
  return [...new Set([quantile(0.25), quantile(0.5), quantile(0.75)])]
}
