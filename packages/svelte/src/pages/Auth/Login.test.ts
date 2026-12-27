// @vitest-environment jsdom
import type { AuthLoginProps } from '@halogenhq/core';
import { router } from '@inertiajs/svelte';
import { cleanup, fireEvent, screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import Login from '@/pages/Auth/Login.svelte';
import { english } from '@/test/catalog';
import { textOf } from '@/test/events';
import { page } from '@/test/page.svelte';
import { render } from '@/test/render';

afterEach(() => {
    document.body.replaceChildren();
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
    it('takes what the user types into the plain form until its own form replaces it, and the focus', async () => {
        Object.assign(page.props, {
            panel: { path: '/admin', locale: 'en', catalogUrl: english, loginField: 'email' },
        });
        document.body.insertAdjacentHTML('beforeend', plain);
        input('email').value = 'ada@example.com';
        input('password').value = 'secret';
        input('password').focus();
        render(Login, props);

        expect(document.querySelector('[data-halogen-shell]')).toBeNull();
        const password = screen.getByLabelText<HTMLInputElement>(/^Password/);
        await expect.poll(() => password.value).toBe('secret');
        expect(screen.getByLabelText<HTMLInputElement>(/^Email address/).value).toBe('ada@example.com');
        expect(document.activeElement).toBe(password);
    });

    it('says why the panel logged the user out', () => {
        Object.assign(page.props, {
            panel: { path: '/admin', locale: 'en', catalogUrl: english, loginField: 'email' },
        });
        render(Login, { ...props, idleTimeout: 900 });
        expect(textOf(screen.getByRole('status'))).toBe(
            "You were logged out because you weren't active for 15 minutes.",
        );
    });

    it('takes the error of wrong details away as the user types the password again', async () => {
        Object.assign(page.props, {
            panel: { path: '/admin', locale: 'en', catalogUrl: english, loginField: 'email' },
        });
        const wrong = 'Your login details are wrong. Check them and try again.';
        vi.spyOn(router, 'post').mockImplementation((_url, _data, options) => {
            options?.onError?.({ email: wrong }, {});
        });
        render(Login, props);
        await fireEvent.input(screen.getByLabelText(/^Email address/), { target: { value: 'ada@example.com' } });
        await fireEvent.input(screen.getByLabelText(/^Password/), { target: { value: 'wrong' } });
        await fireEvent.click(screen.getByRole('button', { name: 'Log in' }));
        expect(await screen.findByText(wrong)).toBeTruthy();

        await fireEvent.input(screen.getByLabelText(/^Password/), { target: { value: 'right' } });
        expect(screen.queryByText(wrong)).toBeNull();
    });

    it('shows the other ways to log in alone on a panel without a password login, and says so when it has none', async () => {
        Object.assign(page.props, {
            panel: { path: '/admin', locale: 'en', catalogUrl: english, loginField: 'email' },
        });
        render(Login, {
            socialProviders: [{ name: 'okta', label: 'Okta', url: '/admin/auth/okta' }],
        } as AuthLoginProps);
        expect(screen.queryByLabelText(/^Password/)).toBeNull();
        expect(screen.queryByRole('button', { name: 'Log in' })).toBeNull();
        expect(screen.queryByText('Or')).toBeNull();
        expect(screen.getByRole('link', { name: 'Continue with Okta' }).getAttribute('href')).toBe('/admin/auth/okta');

        cleanup();
        render(Login, {} as AuthLoginProps);
        expect(screen.getByText('No login is set up for this browser. Ask an administrator.')).toBeTruthy();
    });
});
