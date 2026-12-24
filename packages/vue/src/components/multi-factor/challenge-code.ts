import type { MessageKey } from '@halogenhq/core';

// What a challenge asks for, of each built-in second factor. A passkey needs none, and a host's provider gets the
// general wording.
const DESCRIPTIONS: Record<string, MessageKey | undefined> = {
    app: 'auth.multi_factor.challenge.app',
    email: 'auth.multi_factor.challenge.email',
    passkey: undefined,
};

export function challengeDescription(provider: string): MessageKey | undefined {
    return Object.hasOwn(DESCRIPTIONS, provider) ? DESCRIPTIONS[provider] : 'auth.multi_factor.challenge.code';
}
