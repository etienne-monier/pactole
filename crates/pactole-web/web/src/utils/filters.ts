/** Translation key of the label of each filter, used by the active-filter chips. */
export const FILTER_LABEL_KEYS: Record<string, string> = {
  from: 'common.from',
  to: 'common.to',
  as_of: 'common.asOf',
  by: 'common.groupedBy',
  depth: 'common.depth',
  convert_to: 'common.currency',
  at: 'common.valuationDate',
  include_warnings: 'common.showWarnings',
  account: 'common.account',
  payee: 'common.payee',
  narration: 'common.narration',
  tag: 'common.tag',
  status: 'common.status',
  uncategorized: 'expenses.uncategorized',
  inactive: 'expenses.inactive',
  compare: 'expenses.compare',
  compare_from: 'expenses.previousPeriod',
  compare_to: 'expenses.previousPeriod',
  diff: 'expenses.diffMode',
  reverse_diff: 'expenses.reverseDiff',
}

/** One applied filter, as shown by a chip. */
export interface ActiveFilter {
  key: string
  label: string
  /** Empty for an enabled switch, whose label says it all. */
  value: string
}

/** Lists the applied filters that differ from their default. */
export function activeFilters(
  query: Record<string, string>,
  translate: (key: string) => string,
): ActiveFilter[] {
  return Object.entries(query).map(([key, value]) => ({
    key,
    label: translate(FILTER_LABEL_KEYS[key] ?? key),
    value: value === 'true' ? '' : value,
  }))
}
