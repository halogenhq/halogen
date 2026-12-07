import { describe, expect, it } from 'vitest';
import { refusedWriteToasts } from './errors';

describe('refusedWriteToasts', () => {
    const translations = { 'errors.forbidden': 'Forbidden', 'errors.descriptions.not_found': 'It is gone.' };

    it("words a 403 with the error page's title and the policy's message", () => {
        const data = { props: { translations, error: { status: 403, message: 'Only moderators approve comments.' } } };
        expect(refusedWriteToasts({ status: 403, data })).toEqual([
            { status: 'danger', title: 'Forbidden', body: 'Only moderators approve comments.' },
        ]);
    });

    it("words any other status with its description, apart from the server's message", () => {
        const data = { props: { translations, error: { status: 404, message: 'Not Found' } } };
        expect(refusedWriteToasts({ status: 404, data })[0].body).toBe('It is gone.');
    });

    it("keeps the toasts that the response sent, such as the rate limit's", () => {
        const toasts = [{ status: 'danger' as const, title: 'Try again in 10 seconds.' }];
        expect(refusedWriteToasts({ status: 429, data: { flash: { toasts } } })).toEqual(toasts);
    });

    it('words a response that is no page at all by its status', () => {
        expect(refusedWriteToasts({ status: 500, data: '<html>' })).toEqual([
            { status: 'danger', title: 'errors.server_error', body: 'errors.descriptions.server_error' },
        ]);
    });
});
