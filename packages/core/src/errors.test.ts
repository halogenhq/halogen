import { describe, expect, it, vi } from 'vitest';
import { wordsOf } from '../test/words';
import { errorDescription, errorsUnder, errorToasts, keepPageOnRefusal, refusedWriteToasts } from './errors';

describe('refusedWriteToasts', () => {
    const t = wordsOf({
        'errors.forbidden': 'No access',
        'errors.descriptions.not_found': 'It is gone.',
        'errors.server_error': 'Something went wrong',
        'errors.descriptions.server_error': 'Please try again.',
    });

    it("words a 403 with the error page's title and the policy's message", () => {
        const data = { props: { error: { status: 403, message: 'Only moderators approve comments.' } } };
        expect(refusedWriteToasts({ status: 403, data }, t)).toEqual([
            { status: 'danger', title: 'No access', body: 'Only moderators approve comments.' },
        ]);
    });

    it("words any other status with its description, apart from the server's message", () => {
        const data = { props: { error: { status: 404, message: 'Not Found' } } };
        expect(refusedWriteToasts({ status: 404, data }, t)[0].body).toBe('It is gone.');
    });

    it("keeps the toasts that the response sent, such as the rate limit's", () => {
        const toasts = [{ status: 'danger' as const, title: 'Try again in 10 seconds' }];
        expect(refusedWriteToasts({ status: 429, data: { flash: { toasts } } }, t)).toEqual(toasts);
    });

    it("keeps the ID that the server's log has of a failure", () => {
        const data = { props: { error: { status: 500, message: 'Server Error' }, requestId: '4bf92f' } };
        expect(refusedWriteToasts({ status: 500, data }, t)).toEqual([
            { status: 'danger', title: 'Something went wrong', body: 'Please try again.', requestId: '4bf92f' },
        ]);
    });

    it('words a response that is no page at all by its status', () => {
        expect(refusedWriteToasts({ status: 500, data: '<html>' }, t)).toEqual([
            { status: 'danger', title: 'Something went wrong', body: 'Please try again.' },
        ]);
    });
});

describe('errorToasts', () => {
    const t = wordsOf({ 'forms.fields.repeater.item': 'Item :position' });

    it('says each message once, with the items that it is about', () => {
        const taken = 'The code has already been taken.';
        const errors = {
            capacity: 'The capacity field must be at least 1.',
            'lines.0.code': taken,
            'lines.2.code': taken,
            'lines.2.parts.4.code': taken,
        };
        expect(errorToasts(errors, t)).toEqual([
            { status: 'danger', title: 'The capacity field must be at least 1.' },
            { status: 'danger', title: taken, body: 'Item 1, Item 3' },
        ]);
    });
});

describe('errorDescription', () => {
    const t = wordsOf({ 'errors.descriptions.forbidden': "You don't have access to this page." });

    it("says a policy's reason, and the catalog's words for a denial that gives none", () => {
        expect(errorDescription(t, { status: 403, message: 'Only admins add staff.' })).toBe('Only admins add staff.');
        expect(errorDescription(t, { status: 403, message: 'This action is unauthorized.' })).toBe(
            "You don't have access to this page.",
        );
        expect(errorDescription(t, { status: 403, message: '' })).toBe("You don't have access to this page.");
    });
});

describe('errorsUnder', () => {
    it('names the fields under a name by their own, and leaves the others out', () => {
        const errors = { columns: 'Choose one.', 'options.campaign': 'Too long.', 'options.links.0.url': 'Invalid.' };
        expect(errorsUnder(errors, 'options')).toEqual({ campaign: 'Too long.', 'links.0.url': 'Invalid.' });
    });
});

describe('errorDescription', () => {
    const t = wordsOf({
        'errors.descriptions.forbidden': 'You may not open this page.',
        'errors.descriptions.not_found': 'It is gone.',
    });

    it("says a 402's, a 403's and a 410's own message, and any other status's description", () => {
        expect(errorDescription(t, { status: 403, message: 'Only editors publish.' })).toBe('Only editors publish.');
        expect(errorDescription(t, { status: 410, message: 'The link expired.' })).toBe('The link expired.');
        expect(errorDescription(t, { status: 403, message: '' })).toBe('You may not open this page.');
        expect(errorDescription(t, { status: 402, message: 'The Forge has no subscription.' })).toBe(
            'The Forge has no subscription.',
        );
        expect(errorDescription(t, { status: 404, message: 'Not Found' })).toBe('It is gone.');
    });
});

describe('keepPageOnRefusal', () => {
    const t = wordsOf({ 'errors.forbidden': 'No access' });

    it('hands each toast of a refusal to `notify` alone, and lets an ended session through', () => {
        const notify = vi.fn();
        const refused = keepPageOnRefusal(t, notify)!;
        const data = { props: { error: { message: 'Only moderators approve.' } } };
        expect(refused({ status: 403, data } as never)).toBe(false);
        expect(notify.mock.calls).toEqual([
            [expect.objectContaining({ status: 'danger', body: 'Only moderators approve.' })],
        ]);
        expect(refused({ status: 401, data: {} } as never)).toBeUndefined();
        expect(notify).toHaveBeenCalledOnce();
    });
});
