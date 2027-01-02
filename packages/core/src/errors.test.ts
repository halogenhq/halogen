import { describe, expect, it, vi } from 'vitest';
import { wordsOf } from '../test/words';
import type { Panel } from './contract.gen';
import {
    errorDescription,
    errorsUnder,
    errorToasts,
    keepPageOnRefusal,
    refusalToast,
    refusedWriteToasts,
} from './errors';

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

describe('an answer from in front of the panel', () => {
    const t = wordsOf({
        'errors.blocked': 'Blocked',
        'errors.descriptions.blocked': 'A firewall answered :status.',
        'errors.forbidden': 'No access',
        'errors.too_many_requests': 'Too many requests',
        'errors.content_too_large': 'Too large',
    });
    const panel = { path: '/admin' } as Panel;
    const answer = (status: number, data: unknown = '<html>', headers = {}) => ({ status, data, headers });

    it.each([400, 403, 406, 414, 431])('toasts a %i that is no JSON, with its status', (status) => {
        const toast = { status: 'danger', title: 'Blocked', body: `A firewall answered ${status}.` };
        expect(refusalToast(panel, t, answer(status) as never)).toEqual(toast);
        expect(refusedWriteToasts(answer(status), t)).toEqual([toast]);
    });

    it.each([
        [413, 'Too large'],
        [429, 'Too many requests'],
    ])('says what a %i means', (status, title) => {
        expect(refusalToast(panel, t, answer(status) as never)).toMatchObject({ title });
        expect(refusedWriteToasts(answer(status), t)).toMatchObject([{ title }]);
    });

    it("says the panel's own words of the status", () => {
        const errorNotifications = { 403: { title: 'Use the VPN' } };
        expect(refusalToast({ ...panel, errorNotifications }, t, answer(403) as never)).toMatchObject({
            title: 'Use the VPN',
        });
    });

    it.each([
        ["the panel's error page", answer(403, { component: 'Halogen/Error' }, { 'x-inertia': 'true' })],
        ["the application's message", answer(403, { message: 'Only admins.' })],
        ["the application's failure", answer(500)],
        ['what loads the page anew', answer(403, '<html>', { 'cf-mitigated': 'challenge' })],
        ['an ended session', answer(401)],
    ])('leaves %s alone', (_, response) => {
        expect(refusalToast(panel, t, response as never)).toBeUndefined();
    });

    it('leaves each to Inertia where the panel toasts no failure', () => {
        expect(refusalToast({ ...panel, withoutErrorNotifications: true }, t, answer(403) as never)).toBeUndefined();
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
        for (const message of ['This action is unauthorized.', 'Forbidden', '']) {
            expect(errorDescription(t, { status: 403, message })).toBe("You don't have access to this page.");
        }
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
        expect(refused({ status: 403, data, headers: {} } as never)).toBe(false);
        expect(notify.mock.calls).toEqual([
            [expect.objectContaining({ status: 'danger', body: 'Only moderators approve.' })],
        ]);
        expect(refused({ status: 401, data: {}, headers: {} } as never)).toBeUndefined();
        const challenge = { status: 403, data: '<html>', headers: { 'cf-mitigated': 'challenge' } };
        expect(refused(challenge as never)).toBeUndefined();
        expect(notify).toHaveBeenCalledOnce();
    });
});
