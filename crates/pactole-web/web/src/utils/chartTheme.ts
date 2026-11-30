/** ECharts theme object; the light theme keeps the library defaults. */
export type ChartTheme = Record<string, unknown>

/** Colors of the calendar cells that have no expenses. */
export const CALENDAR_EMPTY = { light: '#eeeeee', dark: '#3a3d42' } as const

const DARK = {
  text: '#d0d3d9',
  line: '#5c6068',
  grid: '#3a3d42',
  surface: '#1e2024',
}

/** Returns the ECharts theme of the interface theme. */
export function chartTheme(dark: boolean): ChartTheme {
  if (!dark) {
    return { backgroundColor: 'transparent', calendar: { itemStyle: { borderColor: '#ffffff' } } }
  }
  const axis = {
    axisLine: { lineStyle: { color: DARK.line } },
    axisTick: { lineStyle: { color: DARK.line } },
    axisLabel: { color: DARK.text },
    splitLine: { lineStyle: { color: DARK.grid } },
  }
  return {
    backgroundColor: 'transparent',
    textStyle: { color: DARK.text },
    categoryAxis: axis,
    valueAxis: axis,
    legend: { textStyle: { color: DARK.text } },
    tooltip: {
      backgroundColor: DARK.surface,
      borderColor: DARK.line,
      textStyle: { color: DARK.text },
    },
    calendar: {
      itemStyle: { borderColor: DARK.surface },
      splitLine: { lineStyle: { color: DARK.line } },
      dayLabel: { color: DARK.text },
      monthLabel: { color: DARK.text },
    },
  }
}
