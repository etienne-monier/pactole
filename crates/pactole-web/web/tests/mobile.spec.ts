import { describe, expect, it } from 'vitest'

import { formatAxisNumber } from '@/i18n/format'
import { CALENDAR_EMPTY, chartTheme } from '@/utils/chartTheme'
import {
  HIDDEN_AMOUNT,
  buildBarOption,
  buildCashFlowOption,
  horizontalChartHeight,
  rowsToChartData,
} from '@/utils/charts'
import { activeFilters } from '@/utils/filters'

const data = rowsToChartData(
  Array.from({ length: 8 }, (_, index) => ({
    label: `Account ${index}`,
    amounts: [{ commodity: 'EUR', number: `${1000 + index}.50` }],
  })),
)
const format = (value: string) => `<${value}>`

describe('formatAxisNumber', () => {
  it('abbreviates large ticks', () => {
    expect(formatAxisNumber(12345, 'en')).toBe('12.3K')
    expect(formatAxisNumber(-1500000, 'en')).toBe('-1.5M')
    expect(formatAxisNumber(250, 'en')).toBe('250')
  })
})

describe('compact charts', () => {
  const axisLabel = (option: ReturnType<typeof buildBarOption>) =>
    (option.xAxis as { axisLabel: { rotate: number; width?: number } }).axisLabel

  it('rotates crowded labels on large screens only', () => {
    expect(axisLabel(buildBarOption(data, { format })).rotate).toBe(30)
    const compact = axisLabel(buildBarOption(data, { format, compact: true }))
    expect(compact.rotate).toBe(0)
    expect(compact.width).toBe(84)
  })

  it('uses the compact formatter for ticks and the exact one for tooltips', () => {
    const option = buildBarOption(data, { format, axisFormat: () => 'tick' })
    const ticks = option.yAxis as { axisLabel: { formatter: (value: number) => string } }
    expect(ticks.axisLabel.formatter(1000)).toBe('tick')
    const tooltip = option.tooltip as { formatter: (params: unknown) => string }
    expect(
      tooltip.formatter([{ seriesName: 'EUR', dataIndex: 0, data: { exact: '1000.50', commodity: 'EUR' } }]),
    ).toContain('&lt;1000.50&gt;')
  })

  it('hides tooltip amounts in privacy mode', () => {
    const option = buildCashFlowOption(
      {
        categories: ['Jan'],
        series: [{ name: 'Income', commodity: 'EUR', values: [5], exact: ['5'] }],
      },
      { format, hideAmounts: true },
    )
    const tooltip = option.tooltip as { formatter: (params: unknown) => string }
    const html = tooltip.formatter([{ seriesName: 'Income', data: { exact: '5' } }])
    expect(html).toContain(HIDDEN_AMOUNT)
    expect(html).not.toContain('5>')
  })

  it('gives horizontal charts a height proportional to their rows', () => {
    expect(horizontalChartHeight(8)).toBeGreaterThan(horizontalChartHeight(3))
    expect(horizontalChartHeight(0)).toBe(160)
  })
})

describe('chartTheme', () => {
  it('keeps the library defaults in light mode and recolors axes in dark mode', () => {
    expect(chartTheme(false)).not.toHaveProperty('valueAxis')
    expect(chartTheme(true)).toHaveProperty('valueAxis')
    expect(CALENDAR_EMPTY.dark).not.toBe(CALENDAR_EMPTY.light)
  })
})

describe('activeFilters', () => {
  it('labels each applied filter and drops the value of enabled switches', () => {
    const translate = (key: string) => `t(${key})`
    expect(activeFilters({ from: '2026-01-01', include_warnings: 'true' }, translate)).toEqual([
      { key: 'from', label: 't(common.from)', value: '2026-01-01' },
      { key: 'include_warnings', label: 't(common.showWarnings)', value: '' },
    ])
  })
})
