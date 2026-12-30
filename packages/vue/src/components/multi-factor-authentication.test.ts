// @vitest-environment jsdom
import type { MultiFactorAuthenticationState } from '@halogenhq/core';
import { fireEvent, screen, waitFor } from '@testing-library/vue';
import { afterEach, expect, it, vi } from 'vitest';
import { h } from 'vue';
import { cleanup, render } from '@/test/draw';
import MultiFactorAuthentication from '@/components/multi-factor-authentication.vue';
import { english } from '@/test/catalog';

const page = vi.hoisted(() => ({ flash: {} as Record<string, unknown> }));

vi.mock('@inertiajs/vue3', async (original) => ({
    ...(await original<typeof import('@inertiajs/vue3')>()),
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

it('keeps the recovery codes when a reload that carries no flash lands before the user saved them', async () => {
    page.flash = { recoveryCodes: ['aaaa-bbbb', 'cccc-dddd'] };
    const { rerender } = await render(() => h(MultiFactorAuthentication, { state }));
    // The navigation's badges reload right after the page, and their response flashes nothing.
    page.flash = {};
    await rerender(() => h(MultiFactorAuthentication, { state }));
    expect(screen.getByRole('dialog', { name: 'Recovery codes' }).textContent).toContain('aaaa-bbbb');
    await fireEvent.click(screen.getByRole('button', { name: "I've saved them" }));
    return waitFor(() => expect(screen.queryByRole('dialog', { name: 'Recovery codes' })).toBeNull());
});
