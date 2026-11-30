import { effectScope, ref } from 'vue'
import { describe, expect, it, vi } from 'vitest'

import { useChartReport } from '@/composables/useChartReport'
import { amountSeries } from '@/utils/charts'
import { summaryConversion } from '@/utils/currency'
import { monthEndsUntil } from '@/utils/dates'
import { chartDepthParams, savingsRateText, summaryChartParams } from '@/utils/report'

describe('chartDepthParams', () => {
  it('adds a fixed depth when the table shows every account level', () => {
    expect(chartDepthParams({})).toEqual({ depth: '2' })
  })

  it('keeps the table response when a grouping or depth is chosen', () => {
    expect(chartDepthParams({ depth: '3' })).toBeNull()
    expect(chartDepthParams({ by: 'payee' })).toBeNull()
  })
})

describe('summaryChartParams', () => {
  it('adds the summary currency when the filters set none', () => {
    expect(summaryChartParams({ by: 'tag' }, 'EUR')).toEqual({ by: 'tag', convert_to: 'EUR' })
    expect(summaryChartParams({}, 'EUR')).toEqual({ depth: '2', convert_to: 'EUR' })
  })

  it('keeps the filtered currency and reuses the table when nothing differs', () => {
    expect(summaryChartParams({ depth: '3', convert_to: 'USD' }, 'USD')).toBeNull()
    expect(summaryChartParams({ by: 'tag' }, '')).toBeNull()
    expect(summaryChartParams({ convert_to: 'USD' }, 'EUR')).toEqual({
      convert_to: 'USD',
      depth: '2',
    })
  })
})

describe('summaryConversion', () => {
  it('converts only into an explicit commodity', () => {
    expect(summaryConversion('', '', '')).toEqual({})
    expect(summaryConversion('EUR', '', '2026-01-01')).toEqual({ convert_to: 'EUR' })
    expect(summaryConversion('USD', 'USD', '2026-01-01')).toEqual({
      convert_to: 'USD',
      at: '2026-01-01',
    })
  })
})

describe('monthEndsUntil', () => {
  it('ends on the given date and goes back by calendar month', () => {
    expect(monthEndsUntil('2026-03-15', 3)).toEqual(['2026-01-31', '2026-02-28', '2026-03-15'])
  })
})

describe('summary values', () => {
  it('keeps the exact amount out of the savings rate formatting', () => {
    expect(savingsRateText([{ commodity: 'EUR', number: '12.5' }], 'EUR', 'en')).toBe('12.5 %')
    expect(savingsRateText([], 'EUR', 'en')).toBeNull()
  })

  it('maps amounts to one commodity, with gaps for absent ones', () => {
    expect(
      amountSeries([[{ commodity: 'EUR', number: '1.5' }], [{ commodity: 'USD', number: '2' }], null], 'EUR'),
    ).toEqual([1.5, null, null])
  })
})

describe('useChartReport', () => {
  it('loads the chart request only when it differs from the table request', async () => {
    const fetcher = vi.fn(async (params: { depth?: string }) => params)
    const params = ref<{ depth?: string }>({})
    const scope = effectScope()
    const report = scope.run(() =>
      useChartReport(params, fetcher, (value) => chartDepthParams(value)),
    )!

    await report.run()
    expect(fetcher).toHaveBeenCalledTimes(2)
    expect(report.chartResponse.value).toEqual({ depth: '2' })
    expect(report.main.data.value).toEqual({})

    params.value = { depth: '3' }
    await report.run()
    expect(fetcher).toHaveBeenCalledTimes(3)
    expect(report.chartResponse.value).toEqual({ depth: '3' })
    scope.stop()
  })
})
