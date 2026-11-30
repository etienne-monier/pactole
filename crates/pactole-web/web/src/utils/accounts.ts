import type { AccountDeclaration } from '@/api/types'

/**
 * Lists the account filter suggestions: every declared account and each of
 * its parents, since the register also accepts an account prefix.
 */
export function accountSuggestions(accounts: readonly AccountDeclaration[]): string[] {
  const names = new Set<string>()
  for (const account of accounts) {
    const segments = account.name.split(':')
    for (let length = 1; length <= segments.length; length += 1) {
      names.add(segments.slice(0, length).join(':'))
    }
  }
  return [...names].sort()
}
