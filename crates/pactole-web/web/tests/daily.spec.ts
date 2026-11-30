import { describe, expect, it } from 'vitest'

import { calendarPoints, dailyAmount, intensityThresholds } from '@/utils/daily'

const day = (date: string, expenses: string, commodity = 'EUR') => ({
  date,
  income: [],
  expenses: [{ commodity, number: expenses }],
  net: [{ commodity, number: `-${expenses}` }],
})

describe('daily dashboard calculations', () => {
  it('reads the amount of the selected commodity only', () => {
    expect(dailyAmount(day('2026-01-01', '12.50'), 'expenses', 'EUR')).toBe('12.50')
    expect(dailyAmount(day('2026-01-01', '12.50', 'USD'), 'expenses', 'EUR')).toBe('0')
  })

  it('fills inactive calendar dates with zero', () => {
    expect(calendarPoints([day('2026-01-02', '2')], 'expenses', 'EUR', '2026-01-01', '2026-01-03')).toEqual([
      ['2026-01-01', '0'], ['2026-01-02', '2'], ['2026-01-03', '0'],
    ])
  })

  it('computes unique ascending quartile thresholds of the positive values', () => {
    expect(intensityThresholds([0, 0, 10, 20, 30, 40, 1000])).toEqual([20, 30, 40])
    expect(intensityThresholds([5, 5, 5])).toEqual([5])
    expect(intensityThresholds([0, -3])).toEqual([])
  })
})
