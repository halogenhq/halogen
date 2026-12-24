// @vitest-environment jsdom
import type { AuthConfirmPasswordProps, SharedProps } from '@halogenhq/core';
import * as inertia from '@inertiajs/vue3';
import { router } from '@inertiajs/vue3';
import { fireEvent, screen } from '@testing-library/vue';
import { h, nextTick } from 'vue';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import ConfirmPassword from '@/pages/Auth/ConfirmPassword.vue';
import { english } from '@/test/catalog';
import { cleanup, render, showPage } from '@/test/draw';
import { layoutOf } from '@/test/layout';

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

const description = (page: AuthConfirmPasswordProps) => layoutOf(ConfirmPassword, page).description;

beforeEach(() => {
    showPage('/admin/confirm-password', shared);
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('the confirm page', () => {
    it('asks a user without a second factor for their password', async () => {
        await render(() => h(ConfirmPassword, props()));
        expect(screen.getByLabelText('Password')).toBeTruthy();
        expect(description(props())).toBeUndefined();
    });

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

    it('has a user with neither a password nor a second factor log in again', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const page = props({ hasPassword: false });
        await render(() => h(ConfirmPassword, page));
        expect(description(page)).toBe('Your account has no password. Log in again to continue.');
        expect(screen.queryByLabelText('Password')).toBeNull();
        await fireEvent.click(screen.getByRole('button', { name: 'Log in again' }));
        expect(post).toHaveBeenCalledWith('/admin/logout', {}, expect.any(Object));
    });
});
