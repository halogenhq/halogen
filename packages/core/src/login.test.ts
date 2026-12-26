import { describe, expect, it, vi } from 'vitest';
import type { Component } from './contract.gen';
import { createFormSession } from './form-session';
import { translator } from './i18n';
import { clearLoginError, frameDraft } from './login';

function data(entries: [string, string][]) {
    const form = new FormData();
    for (const [name, value] of entries) form.append(name, value);
    return form;
}

describe('frameDraft', () => {
    it('keeps the login, the password and a ticked "Remember me"', () => {
        const typed = data([
            ['_token', 'csrf'],
            ['email', 'ada@example.com'],
            ['password', 'secret'],
            ['remember', '1'],
        ]);
        expect(frameDraft(typed, 'email')).toEqual({ email: 'ada@example.com', password: 'secret', remember: true });
    });

    it('leaves out what is empty and the fields that are not the login', () => {
        const typed = data([
            ['_token', 'csrf'],
            ['username', 'ada'],
            ['email', 'ada@example.com'],
            ['password', ''],
        ]);
        expect(frameDraft(typed, 'username')).toEqual({ username: 'ada' });
    });
});

describe('clearLoginError', () => {
    const wrong = { email: 'Your login details are wrong. Check them and try again.' };
    const session = () => {
        const components = [
            { component: 'TextInput', name: 'email', label: 'Email address' },
            { component: 'TextInput', name: 'password', label: 'Password' },
            { component: 'Checkbox', name: 'remember', label: 'Remember me' },
        ] as Component[];
        const store = createFormSession({ components, operation: 'create', t: translator({}), notify: vi.fn() });
        clearLoginError(store, 'email');
        return store;
    };

    it('takes the error of wrong details away as the password changes, and at nothing else', () => {
        const store = session();
        store.setValue('email', 'ada@example.com');
        store.setValue('password', 'wrong');
        store.setErrors(wrong);
        store.setValue('remember', true);
        expect(store.getSnapshot().errors).toEqual(wrong);

        store.setValue('password', 'right');
        expect(store.getSnapshot().errors).toEqual({});
    });

    it('keeps the error of an empty login field', () => {
        const store = session();
        store.setErrors({ email: 'The email address field is required.', password: 'The password field is required.' });
        store.setValue('password', 'secret');
        expect(store.getSnapshot().errors).toEqual({ email: 'The email address field is required.' });
    });
});
