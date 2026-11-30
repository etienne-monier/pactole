import { describe, expect, it } from 'vitest'

import type { ComparisonReport, Report } from '@/api/types'
import {
  buildBarOption,
  buildCashFlowOption,
  buildLineOption,
  cashFlowChartData,
  comparisonChartData,
  hasChartData,
  historyChartData,
  netWorthChartData,
  rowsToChartData,
  sectionRows,
  topRows,
} from '@/utils/charts'

function report(overrides: Partial<Report> = {}): Report {
  return {
    title: 'Balance sheet',
    scope: { kind: 'as_of', date: '2026-10-30' },
    sections: [
      {
        title: 'Assets',
        lines: [
          { label: 'Assets:Checking', depth: 2, amounts: [{ commodity: 'EUR', number: '100.00' }] },
          { label: 'Assets:Savings', depth: 2, amounts: [{ commodity: 'EUR', number: '50.00' }] },
        ],
        subtotal: [{ commodity: 'EUR', number: '150.00' }],
      },
      {
        title: 'Liabilities',
        lines: [
          { label: 'Liabilities:Card', depth: 2, amounts: [{ commodity: 'USD', number: '-20.00' }] },
        ],
        subtotal: [{ commodity: 'USD', number: '-20.00' }],
      },
    ],
    totals: [
      { commodity: 'EUR', number: '150.00' },
      { commodity: 'USD', number: '-20.00' },
    ],
    total_label: 'Total',
    valuation: null,
    ...overrides,
  }
}

describe('tooltips', () => {
  const data = rowsToChartData([
    { label: '<b>Shop</b>', amounts: [{ commodity: 'EUR', number: '12.50' }] },
  ])
  const options = { format: (value: string) => value }

  it.each([
    ['bar', buildBarOption],
    ['line', buildLineOption],
  ])('keeps %s tooltips inside the viewport and outside clipping cards', (_, build) => {
    const tooltip = build(data, options).tooltip as Record<string, unknown>
    expect(tooltip.confine).toBe(true)
    expect(tooltip.appendTo).toBe('body')
    expect(tooltip.className).toBe('pactole-chart-tooltip')
    expect(tooltip.trigger).toBe('axis')
  })

  it('still formats exact amounts and escapes labels', () => {
    const tooltip = buildBarOption(data, options).tooltip as {
      formatter: (params: unknown) => string
    }
    const html = tooltip.formatter([
      { axisValueLabel: '<b>Shop</b>', dataIndex: 0, seriesName: 'EUR', data: { value: 12.5, exact: '12.50', commodity: 'EUR' } },
    ])
    expect(html).toContain('&lt;b&gt;Shop&lt;/b&gt;')
    expect(html).toContain('12.50')
  })
})

describe('rowsToChartData', () => {
  it('creates one series per commodity without aggregating', () => {
    const data = rowsToChartData([
      { label: 'A', amounts: [{ commodity: 'EUR', number: '10.50' }] },
      {
        label: 'B',
        amounts: [
          { commodity: 'EUR', number: '20' },
          { commodity: 'USD', number: '5' },
        ],
      },
    ])

    expect(data.categories).toEqual(['A', 'B'])
    expect(data.series.map((series) => series.name)).toEqual(['EUR', 'USD'])
    expect(data.series[0].exact).toEqual(['10.50', '20'])
    expect(data.series[0].values).toEqual([10.5, 20])
    expect(data.series[1].exact).toEqual(['', '5'])
    expect(data.series[1].values).toEqual([null, 5])
  })

  it('applies the category label callback', () => {
    const data = rowsToChartData([{ label: '2026-10', amounts: [] }], (label) => `M:${label}`)
    expect(data.categories).toEqual(['M:2026-10'])
  })
})

describe('report rows', () => {
  it('uses section subtotals for composition charts', () => {
    expect(sectionRows(report()).map((row) => row.label)).toEqual(['Assets', 'Liabilities'])
  })

  it('keeps the largest absolute rows', () => {
    const rows = [
      { label: 'small', amounts: [{ commodity: 'EUR', number: '1' }] },
      { label: 'big', amounts: [{ commodity: 'EUR', number: '-100' }] },
      { label: 'medium', amounts: [{ commodity: 'EUR', number: '20' }] },
    ]
    expect(topRows(rows, 2).map((row) => row.label)).toEqual(['big', 'medium'])
  })
})

describe('historyChartData', () => {
  it('builds one series per section and commodity', () => {
    const data = historyChartData(
      [
        { date: '2026-09-30', report: report() },
        { date: '2026-10-30', report: report() },
      ],
      (date) => date.slice(0, 7),
    )

    expect(data.categories).toEqual(['2026-09', '2026-10'])
    expect(data.series.map((series) => series.name)).toEqual([
      'Assets · EUR',
      'Liabilities · USD',
    ])
    expect(data.series[0].exact).toEqual(['150.00', '150.00'])
  })
})

describe('comparisonChartData', () => {
  it('keeps lines from different sections distinct', () => {
    const comparison: ComparisonReport = {
      title: 'Comparison',
      direction: 'current_minus_previous',
      mode: 'absolute',
      current_period: { start: '2026-10-01', end: '2026-10-31' },
      previous_period: { start: '2026-09-01', end: '2026-09-30' },
      lines: [
        {
          label: 'Same',
          depth: 2,
          section: 'Assets',
          commodity: 'EUR',
          current: '10',
          previous: '8',
          difference: '2',
        },
        {
          label: 'Same',
          depth: 2,
          section: 'Liabilities',
          commodity: 'EUR',
          current: '4',
          previous: '3',
          difference: '1',
        },
      ],
      totals: [],
      valuation: null,
    }

    const data = comparisonChartData(comparison, { current: 'Current', previous: 'Previous' })
    expect(data.categories).toEqual(['Assets · Same', 'Liabilities · Same'])
    expect(data.series.map((series) => series.name)).toEqual([
      'Current · EUR',
      'Previous · EUR',
    ])
    expect(data.series[0].exact).toEqual(['10', '4'])
    expect(data.series[1].exact).toEqual(['8', '3'])
  })
})

describe('hasChartData', () => {
  it('requires a drawable value', () => {
    expect(hasChartData(null)).toBe(false)
    expect(hasChartData({ categories: [], series: [] })).toBe(false)
    expect(
      hasChartData({ categories: ['A'], series: [{ name: 'EUR', values: [null], exact: [''] }] }),
    ).toBe(false)
    expect(
      hasChartData({ categories: ['A'], series: [{ name: 'EUR', values: [0], exact: ['0'] }] }),
    ).toBe(true)
  })
})

describe('cash flow charts', () => {
  const months = [
    {
      month: '2026-01',
      start: '2026-01-01',
      end: '2026-01-31',
      income: [{ commodity: 'EUR', number: '3000.50' }],
      expenses: [{ commodity: 'EUR', number: '1200.25' }],
      net: [{ commodity: 'EUR', number: '1800.25' }],
      savings_rate: [{ commodity: 'EUR', number: '60' }],
    },
    {
      month: '2026-02',
      start: '2026-02-01',
      end: '2026-02-28',
      income: [],
      expenses: [{ commodity: 'USD', number: '5' }],
      net: [],
      savings_rate: [],
    },
  ]
  const labels = { income: 'Income', expenses: 'Expenses', net: 'Balance' }

  it('builds one series per flow for the selected commodity, with exact values', () => {
    const data = cashFlowChartData(months, 'EUR', labels, (month) => month)

    expect(data.categories).toEqual(['2026-01', '2026-02'])
    expect(data.series.map((series) => series.name)).toEqual(['Income', 'Expenses', 'Balance'])
    expect(data.series[0]?.exact).toEqual(['3000.50', '0'])
    expect(data.series[1]?.values).toEqual([1200.25, 0])
  })

  it('draws expenses below the axis while the tooltip keeps the exact amount', () => {
    const data = cashFlowChartData(months, 'EUR', labels, (month) => month)
    const option = buildCashFlowOption(data, { format: (value) => value })
    const series = option.series as { data: { value: number; exact: string }[] }[]

    expect(series[0]?.data[0]?.value).toBe(3000.5)
    expect(series[1]?.data[0]?.value).toBe(-1200.25)
    expect(series[1]?.data[0]?.exact).toBe('1200.25')
    const tooltip = option.tooltip as { appendTo: string }
    expect(tooltip.appendTo).toBe('body')
  })

  it('builds a one-series net-worth chart', () => {
    const data = netWorthChartData(
      [
        { date: '2026-01-31', assets: [], liabilities: [], net_worth: [{ commodity: 'EUR', number: '10' }], change: null, valuation: null },
        { date: '2026-02-28', assets: [], liabilities: [], net_worth: [{ commodity: 'EUR', number: '12.5' }], change: null, valuation: null },
      ],
      'EUR',
      'Net worth',
      (date) => date.slice(0, 7),
    )
    expect(data.series).toHaveLength(1)
    expect(data.series[0]?.exact).toEqual(['10', '12.5'])
    expect(data.categories).toEqual(['2026-01', '2026-02'])
  })

  it('lays horizontal bars out with the categories on the vertical axis', () => {
    const data = rowsToChartData([{ label: 'A', amounts: [{ commodity: 'EUR', number: '1' }] }])
    const option = buildBarOption(data, { format: (value) => value, horizontal: true })
    expect((option.yAxis as { type: string }).type).toBe('category')
    expect((option.xAxis as { type: string }).type).toBe('value')
  })
})
