import { describe, expect, it } from 'vitest';
import { translator } from './i18n';
import { errorDescription, refusedWriteToasts } from './errors';

describe('refusedWriteToasts', () => {
    const t = translator({
        translations: {
            'errors.forbidden': 'Accès interdit',
            'errors.server_error': 'Server error',
            'errors.descriptions.server_error': 'Please try again.',
        },
    });
    const translations = { 'errors.forbidden': 'Forbidden', 'errors.descriptions.not_found': 'It is gone.' };

    it("uses the current page's catalog when the once prop is absent", () => {
        const data = { props: { error: { status: 403, message: 'Accès refusé.' } } };
        expect(refusedWriteToasts({ status: 403, data }, t)).toEqual([
            { status: 'danger', title: 'Accès interdit', body: 'Accès refusé.' },
        ]);
    });

    it("words a 403 with the error page's title and the policy's message", () => {
        const data = { props: { translations, error: { status: 403, message: 'Only moderators approve comments.' } } };
        expect(refusedWriteToasts({ status: 403, data }, t)).toEqual([
            { status: 'danger', title: 'Forbidden', body: 'Only moderators approve comments.' },
        ]);
    });

    it("words any other status with its description, apart from the server's message", () => {
        const data = { props: { translations, error: { status: 404, message: 'Not Found' } } };
        expect(refusedWriteToasts({ status: 404, data }, t)[0].body).toBe('It is gone.');
    });

    it("keeps the toasts that the response sent, such as the rate limit's", () => {
        const toasts = [{ status: 'danger' as const, title: 'Try again in 10 seconds.' }];
        expect(refusedWriteToasts({ status: 429, data: { flash: { toasts } } }, t)).toEqual(toasts);
    });

    it('words a response that is no page at all by its status', () => {
        expect(refusedWriteToasts({ status: 500, data: '<html>' }, t)).toEqual([
            { status: 'danger', title: 'Server error', body: 'Please try again.' },
        ]);
    });
});

describe('errorDescription', () => {
    const t = translator({
        translations: {
            'errors.descriptions.forbidden': 'You may not open this page.',
            'errors.descriptions.not_found': 'It is gone.',
        },
    });

    it("says a 403's and a 410's own message, and any other status's description", () => {
        expect(errorDescription(t, { status: 403, message: 'Only editors publish.' })).toBe('Only editors publish.');
        expect(errorDescription(t, { status: 410, message: 'The link expired.' })).toBe('The link expired.');
        expect(errorDescription(t, { status: 403, message: '' })).toBe('You may not open this page.');
        expect(errorDescription(t, { status: 404, message: 'Not Found' })).toBe('It is gone.');
    });
});
