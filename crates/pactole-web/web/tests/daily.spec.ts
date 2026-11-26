import { describe, expect, it } from 'vitest'

import { addDecimalStrings, aggregateMonthly, calendarPoints, compareDecimalStrings, rankDays } from '@/utils/daily'

const day = (date: string, net: string, commodity = 'EUR') => ({ date, income: [], expenses: [], net: [{ commodity, number: net }] })

describe('daily dashboard calculations', () => {
  it('adds decimal strings exactly', () => {
    expect(addDecimalStrings('0.1', '0.2')).toBe('0.3')
    expect(addDecimalStrings('-10.25', '2.5')).toBe('-7.75')
  })

  it('aggregates only the selected commodity', () => {
    const result = aggregateMonthly([day('2026-01-01', '0.1'), day('2026-01-02', '20', 'USD')], 'EUR')
    expect(result[0].net).toBe('0.1')
  })

  it('sorts exact decimal daily results', () => {
    expect(compareDecimalStrings('10.2', '10.10')).toBe(1)
    expect(rankDays([day('2026-01-01', '10.2'), day('2026-01-02', '10.10')], 'EUR', true, 1)[0].date).toBe('2026-01-01')
  })

  it('fills inactive calendar dates with zero', () => {
    expect(calendarPoints([day('2026-01-02', '2')], 'EUR', '2026-01-01', '2026-01-03')).toEqual([
      ['2026-01-01', '0'], ['2026-01-02', '2'], ['2026-01-03', '0'],
    ])
  })
})
