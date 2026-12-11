import { describe, expect, it } from 'vitest';
import { frameDraft } from './login';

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
