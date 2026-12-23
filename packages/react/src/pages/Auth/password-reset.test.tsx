// @vitest-environment jsdom
import type { AuthRequestPasswordResetProps, AuthResetPasswordProps, SharedProps } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import RequestPasswordReset from '@/pages/Auth/RequestPasswordReset';
import ResetPassword from '@/pages/Auth/ResetPassword';
import { english } from '@/test/catalog';

// A panel whose users log in with a username still resets a password by email.
const shared = {
    panel: { path: '/admin', locale: 'en', catalogUrl: english, loginField: 'username' },
} as unknown as SharedProps;

beforeEach(() => {
    vi.mocked(usePage).mockReturnValue({ props: shared } as unknown as ReturnType<typeof usePage>);
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('the password reset pages', () => {
    it('ask for an email address, whatever the users log in with', () => {
        const [, page] = RequestPasswordReset.layout(shared) as unknown as [unknown, { description: string }];
        expect(page.description).toContain('Enter your email address');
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
        render(<RequestPasswordReset {...props} />);
        fireEvent.change(await screen.findByLabelText(/^Email address/), { target: { value: 'ada@example.com' } });
        fireEvent.click(screen.getByRole('button', { name: 'Email password reset link' }));

        const answer = await screen.findByText(/^If an account matches ada@example\.com/);
        expect(document.activeElement, 'the answer takes the focus of the form that left').toBe(answer);
        expect(screen.queryByLabelText(/^Email address/)).toBeNull();

        fireEvent.click(screen.getByRole('button', { name: 'Send again' }));
        await screen.findByText("We've sent the link again, if an account matches.");
        expect(post.mock.calls.map(([, data]) => data)).toEqual([
            { email: 'ada@example.com' },
            { email: 'ada@example.com' },
        ]);

        post.mockImplementation((_url, _data, options) => {
            void options?.onError?.({ email: 'Too many attempts. Try again in 40 seconds.' }, {} as never);
            options?.onFinish?.({} as never);
        });
        fireEvent.click(screen.getByRole('button', { name: 'Send again' }));
        expect(await screen.findByText('Too many attempts. Try again in 40 seconds.')).toBeTruthy();
        expect(screen.queryByText("We've sent the link again, if an account matches.")).toBeNull();

        fireEvent.click(screen.getByRole('button', { name: 'Use another address' }));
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
        render(<ResetPassword {...props} />);

        expect((await screen.findByLabelText<HTMLInputElement>(/^Email address/)).value).toBe('ada@example.com');
        fireEvent.change(screen.getByLabelText(/^New password/), { target: { value: 'correct horse' } });
        fireEvent.click(screen.getByRole('button', { name: 'Reset password' }));
        expect(post).toHaveBeenCalledWith(
            '/admin/reset-password',
            expect.objectContaining({ token: 'a-token', email: 'ada@example.com', password: 'correct horse' }),
            expect.any(Object),
        );
    });
});
