// @vitest-environment jsdom
import type { AuthLoginProps } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import Login from '@/pages/Auth/Login';
import { english } from '@/test/catalog';

afterEach(() => {
    cleanup();
    document.body.innerHTML = '';
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
});

const props = {
    form: {
        components: [
            { component: 'TextInput', name: 'email', label: 'Email address', required: true, autofocus: true },
            { component: 'TextInput', name: 'password', label: 'Password', required: true, type: 'password' },
        ],
    },
    url: '/admin/login',
} as unknown as AuthLoginProps;

const plain = `<div data-halogen-shell="auth"><form data-halogen-login>
    <input name="email"><input name="password" type="password">
</form></div>`;

const input = (name: string) => document.querySelector<HTMLInputElement>(`[data-halogen-login] [name="${name}"]`)!;

describe('the login page', () => {
    it('takes what the user types into the plain form until its own form replaces it, and the focus', () => {
        const page = { props: { panel: { path: '/admin', locale: 'en', catalogUrl: english, loginField: 'email' } } };
        vi.mocked(usePage).mockReturnValue(page as unknown as ReturnType<typeof usePage>);
        document.body.insertAdjacentHTML('beforeend', plain);
        input('email').value = 'ada@example.com';
        input('email').focus();

        // Renders after the page and before either commits, as a key pressed meanwhile lands.
        function Typing() {
            input('password').value = 'secret';
            input('password').focus();
            return null;
        }
        render(
            <>
                <Login {...props} />
                <Typing />
            </>,
        );

        expect(document.querySelector('[data-halogen-shell]')).toBeNull();
        expect(screen.getByLabelText<HTMLInputElement>(/^Email address/).value).toBe('ada@example.com');
        const password = screen.getByLabelText<HTMLInputElement>(/^Password/);
        expect(password.value).toBe('secret');
        expect(document.activeElement).toBe(password);
    });
});
