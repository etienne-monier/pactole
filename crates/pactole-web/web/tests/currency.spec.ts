import { describe, expect, it } from 'vitest'

import { observedCommodities, resolveCurrency } from '@/utils/currency'

describe('resolveCurrency', () => {
  it('prefers the user choice, then the configured currency', () => {
    expect(resolveCurrency('USD', 'EUR', ['EUR', 'USD'])).toBe('USD')
    expect(resolveCurrency('', 'EUR', ['EUR', 'USD'])).toBe('EUR')
    expect(resolveCurrency(null, null, ['EUR'])).toBe('EUR')
  })

  it('asks the user to choose when the ledger has several commodities', () => {
    expect(resolveCurrency('', '', ['EUR', 'USD'])).toBe('')
    expect(resolveCurrency(undefined, undefined, [])).toBe('')
  })
})

describe('observedCommodities', () => {
  it('lists each commodity once, sorted', () => {
    expect(
      observedCommodities(
        [{ commodity: 'USD', number: '1' }],
        undefined,
        [{ commodity: 'EUR', number: '2' }, { commodity: 'USD', number: '3' }],
      ),
    ).toEqual(['EUR', 'USD'])
  })
})
