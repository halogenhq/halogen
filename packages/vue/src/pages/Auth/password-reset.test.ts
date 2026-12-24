// @vitest-environment jsdom
import type { AuthRequestPasswordResetProps, AuthResetPasswordProps, SharedProps } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { fireEvent, screen } from '@testing-library/vue';
import { h, nextTick } from 'vue';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import RequestPasswordReset from '@/pages/Auth/RequestPasswordReset.vue';
import ResetPassword from '@/pages/Auth/ResetPassword.vue';
import { english } from '@/test/catalog';
import { cleanup, render, showPage } from '@/test/draw';
import { layoutOf } from '@/test/layout';

// A panel whose users log in with a username still resets a password by email.
const shared = {
    panel: { path: '/admin', locale: 'en', catalogUrl: english, loginField: 'username' },
} as unknown as SharedProps & Record<string, unknown>;

beforeEach(() => {
    showPage('/admin/password-reset/request', shared);
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('the password reset pages', () => {
    it('ask for an email address, whatever the users log in with', async () => {
        expect(layoutOf(RequestPasswordReset, shared).description).toContain('Enter your email address');
    });

    it('answer in the place of the form, which offers to send the link again', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation((_url, _data, options) => {
            options?.onStart?.({} as never);
            void options?.onSuccess?.({ props: shared, flash: {} } as never, {} as never);
            options?.onFinish?.({} as never);
        });
        const props = {
            form: { components: [{ component: 'TextInput', name: 'email', label: 'Email address', required: true }] },
            url: '/admin/forgot-password',
            loginUrl: '/admin/login',
        } as unknown as AuthRequestPasswordResetProps & SharedProps;
        await render(() => h(RequestPasswordReset, props));
        await fireEvent.input(await screen.findByLabelText(/^Email address/), { target: { value: 'ada@example.com' } });
        await fireEvent.click(screen.getByRole('button', { name: 'Send reset link' }));

        const answer = await screen.findByText(/^If ada@example\.com has an account/);
        expect(document.activeElement, 'the answer takes the focus of the form that left').toBe(answer);
        expect(screen.queryByLabelText(/^Email address/)).toBeNull();

        await fireEvent.click(screen.getByRole('button', { name: 'Send again' }));
        await screen.findByText('Link sent again, if the account exists');
        expect(post.mock.calls.map(([, data]) => data)).toEqual([
            { email: 'ada@example.com' },
            { email: 'ada@example.com' },
        ]);

        post.mockImplementation((_url, _data, options) => {
            void options?.onError?.({ email: 'Too many attempts. Try again in 40 seconds.' }, {} as never);
            options?.onFinish?.({} as never);
        });
        await fireEvent.click(screen.getByRole('button', { name: 'Send again' }));
        expect(await screen.findByText('Too many attempts. Try again in 40 seconds.')).toBeTruthy();
        expect(screen.queryByText('Link sent again, if the account exists')).toBeNull();

        await fireEvent.click(screen.getByRole('button', { name: 'Use another address' }));
        expect((await screen.findByLabelText<HTMLInputElement>(/^Email address/)).value).toBe('ada@example.com');
    });

    it("show the link's address and send it with the new password", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const props = {
            form: {
                components: [
                    { component: 'TextInput', name: 'email', label: 'Email address', required: true, readOnly: true },
                    { component: 'TextInput', name: 'password', label: 'New password', type: 'password' },
                ],
            },
            url: '/admin/reset-password',
            token: 'a-token',
            email: 'ada@example.com',
            isExpired: false,
            requestPasswordResetUrl: '/admin/forgot-password',
        } as unknown as AuthResetPasswordProps;
        await render(() => h(ResetPassword, props));

        expect((await screen.findByLabelText<HTMLInputElement>(/^Email address/)).value).toBe('ada@example.com');
        await fireEvent.input(screen.getByLabelText(/^New password/), { target: { value: 'correct horse' } });
        await fireEvent.click(screen.getByRole('button', { name: 'Reset password' }));
        expect(post).toHaveBeenCalledWith(
            '/admin/reset-password',
            expect.objectContaining({ token: 'a-token', email: 'ada@example.com', password: 'correct horse' }),
            expect.any(Object),
        );
    });
});
