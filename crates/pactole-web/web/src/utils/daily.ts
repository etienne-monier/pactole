import type { DailyFlowDay } from '@/api/types'

/** Adds two decimal strings without converting them to IEEE-754 numbers. */
export function addDecimalStrings(left: string, right: string): string {
  const parse = (value: string): [bigint, number] => {
    const negative = value.startsWith('-')
    const unsigned = negative || value.startsWith('+') ? value.slice(1) : value
    const [whole, fraction = ''] = unsigned.split('.')
    const integer = BigInt(`${whole || '0'}${fraction}` || '0')
    return [negative ? -integer : integer, fraction.length]
  }
  const [leftValue, leftScale] = parse(left)
  const [rightValue, rightScale] = parse(right)
  const scale = Math.max(leftScale, rightScale)
  const value = leftValue * 10n ** BigInt(scale - leftScale) + rightValue * 10n ** BigInt(scale - rightScale)
  const negative = value < 0n
  const digits = (negative ? -value : value).toString().padStart(scale + 1, '0')
  if (scale === 0) return `${negative ? '-' : ''}${digits}`
  const split = digits.length - scale
  return `${negative ? '-' : ''}${digits.slice(0, split)}.${digits.slice(split)}`
    .replace(/\.0+$/, '')
    .replace(/(\.\d*?)0+$/, '$1')
}

/** Compares decimal strings exactly. */
export function compareDecimalStrings(left: string, right: string): number {
  const difference = addDecimalStrings(left, `-${right}`)
  if (difference === '0') return 0
  return difference.startsWith('-') ? -1 : 1
}

/** Returns the amount for a commodity, defaulting to zero. */
export function dailyAmount(day: DailyFlowDay, key: 'income' | 'expenses' | 'net', commodity: string): string {
  return day[key].find((amount) => amount.commodity === commodity)?.number ?? '0'
}

/** Aggregates daily activity into exact monthly totals. */
export function aggregateMonthly(days: readonly DailyFlowDay[], commodity: string) {
  const totals = new Map<string, { income: string; expenses: string; net: string }>()
  for (const day of days) {
    const month = day.date.slice(0, 7)
    const total = totals.get(month) ?? { income: '0', expenses: '0', net: '0' }
    total.income = addDecimalStrings(total.income, dailyAmount(day, 'income', commodity))
    total.expenses = addDecimalStrings(total.expenses, dailyAmount(day, 'expenses', commodity))
    total.net = addDecimalStrings(total.net, dailyAmount(day, 'net', commodity))
    totals.set(month, total)
  }
  return [...totals.entries()].sort(([left], [right]) => left.localeCompare(right)).map(([month, values]) => ({ month, ...values }))
}

/** Ranks the largest positive or negative daily results. */
export function rankDays(days: readonly DailyFlowDay[], commodity: string, descending: boolean, limit: number) {
  return days
    .map((day) => ({ date: day.date, net: dailyAmount(day, 'net', commodity) }))
    .filter((day) => day.net !== '0' && (descending ? !day.net.startsWith('-') : day.net.startsWith('-')))
    .sort((left, right) => (descending ? -1 : 1) * compareDecimalStrings(left.net, right.net))
    .slice(0, limit)
}

/** Produces ECharts calendar points for every day in an inclusive range. */
export function calendarPoints(days: readonly DailyFlowDay[], commodity: string, from: string, to: string) {
  const values = new Map(days.map((day) => [day.date, dailyAmount(day, 'net', commodity)]))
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
