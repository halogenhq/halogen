// @vitest-environment jsdom
import type { AuthMultiFactorChallengeProps } from '@halogenhq/core';
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { AUTH_LINK } from '@/components/auth-link';
import MultiFactorChallenge from '@/pages/Auth/MultiFactorChallenge';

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
    it("put the challenge's way back right after its form, with nothing between to take the column's gaps", () => {
        const { container } = render(<MultiFactorChallenge {...challenge} />);
        const column = container.firstElementChild!;
        expect([...column.children].map((child) => child.tagName)).toEqual(['FORM', 'A']);
        expect(screen.getByRole('link', { name: 'Back to login' }).className).toContain('underline');
    });

    it('draw a secondary action that posts as their secondary links', () => {
        render(<MultiFactorChallenge {...challenge} hasRecovery isLoggedIn />);
        for (const name of ['Use a recovery code', 'Log out']) {
            const button = screen.getByRole('button', { name });
            for (const token of AUTH_LINK.split(' ')) expect(button.classList).toContain(token);
        }
    });
});
