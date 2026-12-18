// @vitest-environment jsdom
import type { AuthConfirmPasswordProps, SharedProps } from '@halogenhq/core';
import * as inertia from '@inertiajs/react';
import { router, usePage } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import ConfirmPassword from '@/pages/Auth/ConfirmPassword';
import { english } from '@/test/catalog';

const shared = { panel: { path: '/admin', locale: 'en', catalogUrl: english } } as unknown as SharedProps;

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

const description = (page: AuthConfirmPasswordProps) => {
    const [, layout] = ConfirmPassword.layout(page) as unknown as [unknown, { description: string }];
    return layout.description;
};

beforeEach(() => {
    vi.mocked(usePage).mockReturnValue({ props: shared } as unknown as ReturnType<typeof usePage>);
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('the confirm page', () => {
    it('asks a user without a second factor for their password', () => {
        render(<ConfirmPassword {...props()} />);
        expect(screen.getByLabelText('Password')).toBeTruthy();
        expect(description(props())).toBe('Enter your password to go on.');
    });

    it("takes a recovery code from a user without their app's phone, under its own instruction alone", () => {
        const describe = vi.spyOn(inertia, 'setLayoutProps');
        const restore = vi.spyOn(inertia, 'resetLayoutProps');
        render(
            <ConfirmPassword
                {...props({
                    providers: [{ id: 'app', label: 'Authenticator app', input: { type: 'code', length: 6 } }],
                    provider: 'app',
                    hasRecovery: true,
                })}
            />,
        );
        expect(document.activeElement).toBe(document.getElementById('mfa-code'));
        fireEvent.click(screen.getByRole('button', { name: 'Use a recovery code' }));
        expect(screen.getByLabelText<HTMLInputElement>('Recovery code').name).toBe('recovery_code');
        expect(describe).toHaveBeenLastCalledWith({ description: 'Enter one of your recovery codes.' });
        expect(screen.queryByText('Enter one of your recovery codes.')).toBeNull();
        fireEvent.click(screen.getByRole('button', { name: 'Use a code instead' }));
        expect(screen.queryByLabelText('Recovery code')).toBeNull();
        expect(restore).toHaveBeenCalledOnce();
    });

    it('has a user with neither a password nor a second factor log in again', () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const page = props({ hasPassword: false });
        render(<ConfirmPassword {...page} />);
        expect(description(page)).toBe('Your account has no password to confirm with. Log in again to go on.');
        expect(screen.queryByLabelText('Password')).toBeNull();
        fireEvent.click(screen.getByRole('button', { name: 'Log in again' }));
        expect(post).toHaveBeenCalledWith('/admin/logout', {}, expect.any(Object));
    });
});
