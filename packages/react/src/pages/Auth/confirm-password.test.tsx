// @vitest-environment jsdom
import type { AuthConfirmPasswordProps, SharedProps } from '@halogenhq/core';
import * as inertia from '@inertiajs/react';
import { usePage } from '@inertiajs/react';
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

beforeEach(() => {
    vi.mocked(usePage).mockReturnValue({ props: shared } as unknown as ReturnType<typeof usePage>);
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('the confirm page', () => {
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
        expect(describe).toHaveBeenLastCalledWith({ description: 'Enter a recovery code' });
        expect(screen.queryByText('Enter a recovery code')).toBeNull();
        fireEvent.click(screen.getByRole('button', { name: 'Use a code' }));
        expect(screen.queryByLabelText('Recovery code')).toBeNull();
        expect(restore).toHaveBeenCalledOnce();
    });
});
