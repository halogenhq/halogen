// @vitest-environment jsdom
import type { MultiFactorAuthenticationState } from '@halogenhq/core';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { MultiFactorAuthentication } from '@/components/multi-factor-authentication';
import { english } from '@/test/catalog';

const page = vi.hoisted(() => ({ flash: {} as Record<string, unknown> }));

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => ({
        component: 'Halogen/Pages/Show',
        props: {
            panel: { locale: 'en', catalogUrl: english, formattingLocale: 'en-GB', path: '/admin', timezone: 'UTC' },
        },
        flash: page.flash,
    }),
}));

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    page.flash = {};
});

const state: MultiFactorAuthenticationState = {
    app: {
        isEnabled: false,
        isRecoverable: true,
        canRegenerateRecoveryCodes: true,
        recoveryCodesRemaining: 8,
        codeLength: 6,
    },
    email: { isEnabled: false, codeLength: 6 },
    isRequired: false,
    confirmUrl: '/admin/confirm-password',
};

it('keeps the recovery codes when a reload that carries no flash lands before the user saved them', () => {
    page.flash = { recoveryCodes: ['aaaa-bbbb', 'cccc-dddd'] };
    const { rerender } = render(<MultiFactorAuthentication state={state} />);
    // The navigation's badges reload right after the page, and their response flashes nothing.
    page.flash = {};
    rerender(<MultiFactorAuthentication state={state} />);
    expect(screen.getByRole('dialog', { name: 'Recovery codes' }).textContent).toContain('aaaa-bbbb');
    fireEvent.click(screen.getByRole('button', { name: "I've saved them" }));
    return waitFor(() => expect(screen.queryByRole('dialog', { name: 'Recovery codes' })).toBeNull());
});
