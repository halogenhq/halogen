// @vitest-environment jsdom
import type { MultiFactorAuthenticationState } from '@halogenhq/core';
import { screen, waitFor } from '@testing-library/svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import MultiFactorAuthentication from '@/components/multi-factor-authentication.svelte';
import { english } from '@/test/catalog';
import { fireEvent } from '@/test/events';
import { page } from '@/test/page.svelte';
import { render } from '@/test/render';

beforeEach(() => {
    page.component = 'Halogen/Pages/Show';
    Object.assign(page.props, {
        panel: { locale: 'en', catalogUrl: english, formattingLocale: 'en-GB', path: '/admin', timezone: 'UTC' },
    });
});

afterEach(() => {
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

it('keeps the recovery codes when a reload that carries no flash lands before the user saved them', async () => {
    page.flash = { recoveryCodes: ['aaaa-bbbb', 'cccc-dddd'] } as never;
    const { rerender } = render(MultiFactorAuthentication, { state });
    // The navigation's badges reload right after the page, and their response flashes nothing.
    page.flash = {};
    await rerender({ state });
    expect(screen.getByRole('dialog', { name: 'Recovery codes' }).textContent).toContain('aaaa-bbbb');
    fireEvent.click(screen.getByRole('button', { name: "I've saved them" }));
    return waitFor(() => expect(screen.queryByRole('dialog', { name: 'Recovery codes' })).toBeNull());
});
