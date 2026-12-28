// @vitest-environment jsdom
import type { AuthConfirmPasswordProps, SharedProps } from '@halogenhq/core';
import * as inertia from '@inertiajs/vue3';
import { fireEvent, screen } from '@testing-library/vue';
import { h } from 'vue';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import ConfirmPassword from '@/pages/Auth/ConfirmPassword.vue';
import { english } from '@/test/catalog';
import { cleanup, render, showPage } from '@/test/draw';

const shared = { panel: { path: '/admin', locale: 'en', catalogUrl: english } } as unknown as SharedProps &
    Record<string, unknown>;

const props = (overrides: Partial<AuthConfirmPasswordProps> = {}): AuthConfirmPasswordProps => ({
    ...shared,
    url: '/admin/confirm-password',
    providers: [],
    provider: null,
    hasPassword: true,
    hasRecovery: false,
    resendUrl: null,
    cancelUrl: '/admin/profile',
    ...overrides,
});

beforeEach(() => {
    showPage('/admin/confirm-password', shared);
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('the confirm page', () => {
    it("takes a recovery code from a user without their app's phone, under its own instruction alone", async () => {
        const describe = vi.spyOn(inertia, 'setLayoutProps');
        const restore = vi.spyOn(inertia, 'resetLayoutProps');
        await render(() =>
            h(
                ConfirmPassword,
                props({
                    providers: [{ id: 'app', label: 'Authenticator app', input: { type: 'code', length: 6 } }],
                    provider: 'app',
                    hasRecovery: true,
                }),
            ),
        );
        expect(document.activeElement).toBe(document.getElementById('mfa-code'));
        await fireEvent.click(screen.getByRole('button', { name: 'Use a recovery code' }));
        expect(screen.getByLabelText<HTMLInputElement>('Recovery code').name).toBe('recovery_code');
        expect(describe).toHaveBeenLastCalledWith({ description: 'Enter a recovery code' });
        expect(screen.queryByText('Enter a recovery code')).toBeNull();
        await fireEvent.click(screen.getByRole('button', { name: 'Use a code' }));
        expect(screen.queryByLabelText('Recovery code')).toBeNull();
        expect(restore).toHaveBeenCalledOnce();
    });
});
