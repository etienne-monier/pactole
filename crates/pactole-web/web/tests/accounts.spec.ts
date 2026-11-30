import { describe, expect, it } from 'vitest'

import { accountSuggestions } from '@/utils/accounts'

const account = (name: string, closed: string | null = null) => ({
  name,
  opened: '2026-01-01',
  closed,
})

describe('accountSuggestions', () => {
  it('adds every parent prefix once, sorted', () => {
    expect(
      accountSuggestions([
        account('Depenses:Alimentation:Courses'),
        account('Depenses:Logement'),
        account('Actifs:Compte-Joint'),
      ]),
    ).toEqual([
      'Actifs',
      'Actifs:Compte-Joint',
      'Depenses',
      'Depenses:Alimentation',
      'Depenses:Alimentation:Courses',
      'Depenses:Logement',
    ])
  })

  it('keeps closed accounts, which still have a history', () => {
    expect(accountSuggestions([account('Capitaux:Ouverture', '2026-01-02')])).toEqual([
      'Capitaux',
      'Capitaux:Ouverture',
    ])
  })
})
