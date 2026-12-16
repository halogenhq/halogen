// @vitest-environment jsdom
import type { AuthResetPasswordProps, SharedProps } from '@halogenhq/core';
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
