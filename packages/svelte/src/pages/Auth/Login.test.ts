// @vitest-environment jsdom
import type { AuthLoginProps } from '@halogenhq/core';
import { screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import Login from '@/pages/Auth/Login.svelte';
import { english } from '@/test/catalog';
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
});
