import type { Amount } from '@/api/types'

/**
 * Resolves the commodity a summary is shown in: the one chosen by the user,
 * then the configured reference currency, then the only commodity of the
 * ledger. Returns an empty string when the user has to choose.
 */
export function resolveCurrency(
  chosen: string | null | undefined,
  configured: string | null | undefined,
  commodities: readonly string[],
): string {
  if (chosen) return chosen
  if (configured) return configured
  return commodities.length === 1 ? (commodities[0] ?? '') : ''
}

/** Lists the commodities present in amount collections, sorted and unique. */
export function observedCommodities(
  ...collections: readonly (readonly Amount[] | null | undefined)[]
): string[] {
  const commodities = new Set<string>()
  for (const amounts of collections) {
    for (const amount of amounts ?? []) commodities.add(amount.commodity)
  }
  return [...commodities].sort()
}

/**
 * Builds the conversion parameters of a summary request: the commodity the
 * summary is shown in, and the valuation date only when the user filtered by
 * a currency (the date requires a target commodity).
 */
export function summaryConversion(
  explicit: string,
  filterCurrency: string,
  valuationDate: string,
): { convert_to?: string; at?: string } {
  if (!explicit) return {}
  return filterCurrency && valuationDate
    ? { convert_to: explicit, at: valuationDate }
    : { convert_to: explicit }
}
