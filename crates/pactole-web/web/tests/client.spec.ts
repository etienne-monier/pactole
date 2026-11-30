import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

import {
  ApiError,
  buildUrl,
  clearApiCache,
  fetchAccounts,
  fetchBalance,
  fetchCashFlow,
  fetchDailyFlow,
  fetchNetWorth,
  fetchSettings,
  isAbortError,
  toApiError,
} from '@/api/client'

describe('buildUrl', () => {
  it('prefixes the API root and encodes the query string', () => {
    expect(buildUrl('/balance', { as_of: '2026-10-30' })).toBe(
      '/api/v1/balance?as_of=2026-10-30',
    )
    expect(buildUrl('/register', { payee: 'Coffee shop' })).toBe(
      '/api/v1/register?payee=Coffee+shop',
    )
  })

  it('omits empty and undefined parameters', () => {
    expect(buildUrl('/income', { from: '', to: undefined, depth: null })).toBe(
      '/api/v1/income',
    )
  })

  it('keeps false booleans, which are meaningful query values', () => {
    expect(buildUrl('/balance', { include_warnings: false })).toBe(
      '/api/v1/balance?include_warnings=false',
    )
  })
})

describe('getJson', () => {
  const report = { data: { title: 'Balance' }, diagnostics: [] }

  beforeEach(() => {
    clearApiCache()
  })

  afterEach(() => {
    vi.unstubAllGlobals()
  })

  it('caches a successful response', async () => {
    const fetchMock = vi.fn().mockResolvedValue(
      new Response(JSON.stringify(report), {
        status: 200,
        headers: { 'content-type': 'application/json' },
      }),
    )
    vi.stubGlobal('fetch', fetchMock)

    await expect(fetchBalance({})).resolves.toEqual(report)
    await expect(fetchBalance({})).resolves.toEqual(report)

    expect(fetchMock).toHaveBeenCalledTimes(1)
  })

  it('keeps the structured error of a failed response and caches nothing', async () => {
    const fetchMock = vi.fn().mockResolvedValue(
      new Response(JSON.stringify({ error: { code: 'invalid-parameter', message: 'bad date' } }), {
        status: 400,
        headers: { 'content-type': 'application/json' },
      }),
    )
    vi.stubGlobal('fetch', fetchMock)

    const error = await fetchBalance({ as_of: 'nope' }).catch((cause: unknown) => cause)
    expect(error).toBeInstanceOf(ApiError)
    expect((error as ApiError).code).toBe('invalid-parameter')
    expect((error as ApiError).message).toBe('bad date')

    await fetchBalance({ as_of: 'nope' }).catch(() => undefined)
    expect(fetchMock).toHaveBeenCalledTimes(2)
  })

  it('rejects a successful response with an unreadable body instead of caching it', async () => {
    const fetchMock = vi.fn().mockResolvedValue(
      new Response('<html>proxy error</html>', {
        status: 200,
        headers: { 'content-type': 'text/html' },
      }),
    )
    vi.stubGlobal('fetch', fetchMock)

    const error = await fetchBalance({}).catch((cause: unknown) => cause)
    expect(error).toBeInstanceOf(ApiError)
    expect((error as ApiError).code).toBe('http-error')

    await fetchBalance({}).catch(() => undefined)
    expect(fetchMock).toHaveBeenCalledTimes(2)
  })

  it('requests the cash-flow, net-worth and settings endpoints', async () => {
    const fetchMock = vi.fn().mockImplementation(
      async () =>
        new Response(JSON.stringify({ data: {}, diagnostics: [] }), {
          status: 200,
          headers: { 'content-type': 'application/json' },
        }),
    )
    vi.stubGlobal('fetch', fetchMock)

    await fetchCashFlow({ from: '2026-01-01', to: '2026-03-31', convert_to: 'EUR' })
    await fetchNetWorth(['2026-01-31', '2026-02-28'], { convert_to: 'EUR' })
    await fetchSettings()

    expect(fetchMock.mock.calls.map((call) => call[0])).toEqual([
      '/api/v1/cash-flow?from=2026-01-01&to=2026-03-31&convert_to=EUR',
      '/api/v1/net-worth?convert_to=EUR&dates=2026-01-31%2C2026-02-28',
      '/api/v1/settings',
    ])
  })

  it('requests the accounts endpoint', async () => {
    const fetchMock = vi.fn().mockResolvedValue(
      new Response(JSON.stringify({ data: { accounts: [] }, diagnostics: [] }), {
        status: 200,
        headers: { 'content-type': 'application/json' },
      }),
    )
    vi.stubGlobal('fetch', fetchMock)

    await fetchAccounts()

    expect(fetchMock.mock.calls[0]?.[0]).toBe('/api/v1/accounts')
  })

  it('requests the daily-flow endpoint with its period and valuation', async () => {
    const fetchMock = vi.fn().mockResolvedValue(
      new Response(JSON.stringify({ data: { commodities: [], days: [], valuation: null }, diagnostics: [] }), {
        status: 200,
        headers: { 'content-type': 'application/json' },
      }),
    )
    vi.stubGlobal('fetch', fetchMock)

    await fetchDailyFlow({ from: '2026-01-01', to: '2026-03-31', convert_to: 'EUR' })

    expect(fetchMock.mock.calls[0]?.[0]).toBe(
      '/api/v1/daily-flow?from=2026-01-01&to=2026-03-31&convert_to=EUR',
    )
  })

  it('rethrows an abort raised while reading the body', async () => {
    const fetchMock = vi.fn().mockResolvedValue({
      ok: true,
      status: 200,
      json: () => Promise.reject(new DOMException('aborted', 'AbortError')),
    } satisfies Partial<Response>)
    vi.stubGlobal('fetch', fetchMock)

    const error = await fetchBalance({}).catch((cause: unknown) => cause)
    expect(isAbortError(error)).toBe(true)

    await fetchBalance({}).catch(() => undefined)
    expect(fetchMock).toHaveBeenCalledTimes(2)
  })
})

describe('errors', () => {
  it('keeps structured API errors', () => {
    const error = new ApiError('invalid-parameter', 'bad date', { field: 'as_of' })
    expect(toApiError(error)).toBe(error)
    expect(error.code).toBe('invalid-parameter')
  })

  it('wraps unknown failures as network errors', () => {
    const error = toApiError(new Error('offline'))
    expect(error.code).toBe('network-error')
    expect(error.message).toBe('offline')
  })

  it('recognises aborted requests', () => {
    expect(isAbortError(new DOMException('aborted', 'AbortError'))).toBe(true)
    expect(isAbortError(new Error('aborted'))).toBe(false)
  })
})
