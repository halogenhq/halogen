// @vitest-environment jsdom
import type { AuthMultiFactorChallengeProps } from '@halogenhq/core';
import { screen, within } from '@testing-library/vue';
import { afterEach, describe, expect, it } from 'vitest';
import { h } from 'vue';
import { cleanup, render } from '@/test/draw';
import MultiFactorChallenge from '@/pages/Auth/MultiFactorChallenge.vue';

afterEach(cleanup);

// The page reads the shared props through `usePage`, so the case passes its own alone.
const challenge = {
    providers: [{ id: 'app', label: 'Authenticator app', input: { type: 'code', length: 6 } }],
    provider: 'app',
    url: '/admin/multi-factor-authentication/challenge',
    hasRecovery: false,
    isLoggedIn: false,
    loginUrl: '/admin/login',
} as AuthMultiFactorChallengeProps;

describe('auth pages', () => {
    it("put the challenge's way back right after its form, with nothing between to take the card's gaps", async () => {
        const { container } = await render(() => h(MultiFactorChallenge, challenge));
        expect([...container.children].map((child) => child.tagName)).toEqual(['FORM', 'A']);
    });

    it('offer the other ways to confirm as links, each to its own provider', async () => {
        const providers = [
            ...challenge.providers,
            { id: 'email', label: 'Email code', input: { type: 'code', length: 6 } },
            { id: 'pigeon', label: 'Pigeon', input: { type: 'code', length: 4 } },
        ] as AuthMultiFactorChallengeProps['providers'];
        await render(() => h(MultiFactorChallenge, { ...challenge, providers }));
        const others = within(screen.getByRole('navigation', { name: 'Other ways to confirm' }));
        expect(others.getAllByRole('link').map((link) => link.getAttribute('href'))).toEqual([
            `${challenge.url}?provider=email`,
            `${challenge.url}?provider=pigeon`,
        ]);
    });

    it('draw a secondary action that posts as their secondary links', async () => {
        const { unmount } = await render(() => h(MultiFactorChallenge, challenge));
        const link = screen.getByRole('link', { name: 'Back to login' }).className;
        unmount();
        await render(() => h(MultiFactorChallenge, { ...challenge, hasRecovery: true, isLoggedIn: true }));
        for (const name of ['Use a recovery code', 'Log out']) {
            expect(screen.getByRole('button', { name }).className).toBe(link);
        }
    });
});
