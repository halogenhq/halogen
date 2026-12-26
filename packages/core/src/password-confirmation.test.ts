// @vitest-environment jsdom
import { http, HttpCancelledError, HttpNetworkError, HttpResponseError, type HttpRequestConfig } from '@inertiajs/core';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import english from '../lang/en.json';
import { registerCatalog } from './catalog';
import type { Panel, PasswordConfirmation } from './contract.gen';
import { challengeDescription, confirmationDescription, confirmFirst, getConfirmation } from './password-confirmation';
import * as ended from './session-ended';
import { followPage } from './toast';

const url = '/admin/confirm-password';
const action = { requiresPasswordConfirmation: true };
const offer = { url, provider: 'email', resendUrl: `${url}/codes`, hasPassword: true } as PasswordConfirmation;

registerCatalog('en.js', english);
const visit = (panel: Partial<Panel>) => {
    const page = { url: '/admin', props: { panel: { path: '/admin', locale: 'en', catalogUrl: 'en.js', ...panel } } };
    document.dispatchEvent(new CustomEvent('inertia:navigate', { detail: { page } }));
};
const notify = vi.fn();
const failure = (status: number) => new HttpResponseError('', { status, data: '{}', headers: {} });

const client = http.getClient();
const requests: HttpRequestConfig[] = [];
let answer: (config: HttpRequestConfig) => unknown;
let unfollow: () => void;

beforeEach(() => {
    notify.mockClear();
    requests.length = 0;
    answer = ({ url: asked }) => (asked === `${url}/status` ? { confirmed: false } : offer);
    http.setClient({
        request: async (config) => {
            requests.push(config);
            return { status: 200, data: JSON.stringify(await answer(config)), headers: {} };
        },
    });
    unfollow = followPage();
    visit({ passwordConfirmationUrl: url });
});

afterEach(() => {
    visit({});
    unfollow();
    http.setClient(client);
    vi.restoreAllMocks();
});

const question = () => getConfirmation()!;
const isOpen = () => getConfirmation()?.open === true;
const settled = () => new Promise((resolve) => setTimeout(resolve));

it('leaves the run to the server where the page names no place to confirm', () => {
    visit({});
    const run = vi.fn();
    confirmFirst(action, run);
    expect(run).toHaveBeenCalledOnce();
    expect(requests).toEqual([]);
});

it('holds one run at a time, whose trigger shows that it waits', async () => {
    const [run, second, waiting] = [vi.fn(), vi.fn(), vi.fn()];
    confirmFirst(action, run, { onWaiting: waiting });
    confirmFirst(action, second);
    await vi.waitFor(() => expect(isOpen()).toBe(true));
    confirmFirst(action, second);
    question().accept(201, notify);
    question().accept(201, notify);
    expect(run).toHaveBeenCalledOnce();
    expect(second).not.toHaveBeenCalled();
    expect(waiting.mock.calls, 'the run says itself that it runs').toEqual([[true]]);
});

it('runs nothing once the user leaves the page', async () => {
    const run = vi.fn();
    const waiting = vi.fn();
    confirmFirst(action, run, { onWaiting: waiting });
    await vi.waitFor(() => expect(isOpen()).toBe(true));
    visit({ passwordConfirmationUrl: url });
    await vi.waitFor(() => expect(waiting).toHaveBeenLastCalledWith(false));
    expect(isOpen()).toBe(false);
    expect(run).not.toHaveBeenCalled();
});

it.each([
    ['whether they confirmed', `${url}/status`, { confirmed: true }],
    ['what it offers', url, offer],
])('runs and asks nothing when the user leaves while the server says %s', async (_, held, late) => {
    let arrive!: (data: unknown) => void;
    const waits = new Promise<unknown>((resolve) => (arrive = resolve));
    const usual = answer;
    answer = (config) => (config.url === held ? waits : usual(config));
    const [run, waiting] = [vi.fn(), vi.fn()];
    confirmFirst(action, run, { onWaiting: waiting });
    await vi.waitFor(() => expect(requests.at(-1)?.url).toBe(held));
    visit({ passwordConfirmationUrl: url });
    arrive(late);
    await vi.waitFor(() => expect(waiting).toHaveBeenLastCalledWith(false));
    await settled();
    expect(run).not.toHaveBeenCalled();
    expect(isOpen()).toBe(false);
});

it('gives up as the modal that asks closes, whose next run asks anew', async () => {
    let arrive!: (data: unknown) => void;
    const waits = new Promise<unknown>((resolve) => (arrive = resolve));
    answer = () => waits;
    const [first, second] = [vi.fn(), vi.fn()];
    const modal = new AbortController();
    confirmFirst(action, first, { signal: modal.signal });
    modal.abort();
    expect(requests[0].signal?.aborted).toBe(true);
    answer = () => ({ confirmed: true });
    confirmFirst(action, second);
    await vi.waitFor(() => expect(second).toHaveBeenCalledOnce());
    arrive({ confirmed: true });
    await settled();
    expect(first).not.toHaveBeenCalled();
});

it('answers nothing for a question that is over, whatever comes late', async () => {
    const [first, second] = [vi.fn(), vi.fn()];
    confirmFirst(action, first);
    await vi.waitFor(() => expect(isOpen()).toBe(true));
    const late = question();
    late.dismiss();
    confirmFirst(action, second);
    await vi.waitFor(() => expect(isOpen()).toBe(true));
    const before = getConfirmation();
    late.accept(201, notify);
    late.refuse(new HttpNetworkError('Lost'), notify);
    await late.choose('app', notify);
    await late.resend(notify);
    late.dismiss();
    expect(getConfirmation()).toBe(before);
    expect(first).not.toHaveBeenCalled();
    expect(second).not.toHaveBeenCalled();
    expect(notify).not.toHaveBeenCalled();
});

it("tells of any failure but a cancelled request's, and keeps the question", async () => {
    const run = vi.fn();
    confirmFirst(action, run);
    await vi.waitFor(() => expect(isOpen()).toBe(true));
    question().refuse(new HttpCancelledError(), notify);
    expect(notify).not.toHaveBeenCalled();
    question().refuse(new HttpNetworkError('Lost'), notify);
    question().accept(200, notify);
    const told = { status: 'danger', title: 'Something went wrong', body: 'Try again, or reload the page' };
    expect(notify.mock.calls).toEqual([[told], [told]]);
    expect(isOpen()).toBe(true);
    expect(run).not.toHaveBeenCalled();
});

it('sends the run when it could not ask, unless the session ended', async () => {
    const end = vi.spyOn(ended, 'endSession').mockImplementation(() => {});
    answer = () => Promise.reject(failure(500));
    const run = vi.fn();
    confirmFirst(action, run);
    await vi.waitFor(() => expect(run).toHaveBeenCalledOnce());
    answer = () => Promise.reject(failure(401));
    confirmFirst(action, run);
    await vi.waitFor(() => expect(end).toHaveBeenCalledOnce());
    expect(run).toHaveBeenCalledOnce();
});

it("sends a new code of the provider shown, and says when another can't be read", async () => {
    confirmFirst(action, vi.fn());
    await vi.waitFor(() => expect(isOpen()).toBe(true));
    await question().resend(notify);
    expect(requests.at(-1)).toMatchObject({ method: 'post', url: `${url}/codes`, data: { provider: 'email' } });
    expect(notify).toHaveBeenLastCalledWith({ status: 'success', title: 'New code sent' });
    answer = () => Promise.reject(failure(500));
    await question().choose('app', notify);
    expect(notify).toHaveBeenLastCalledWith(expect.objectContaining({ status: 'danger' }));
    expect(getConfirmation()).toMatchObject({ confirmation: offer, loading: false });
});

it('describes what each way to confirm asks for', () => {
    expect(challengeDescription('app')).toBe('auth.multi_factor.challenge.app');
    expect(challengeDescription('passkey')).toBeUndefined();
    expect(challengeDescription('constructor')).toBe('auth.multi_factor.challenge.code');
    expect(confirmationDescription({ provider: null, hasPassword: true })).toBeUndefined();
    expect(confirmationDescription({ provider: null, hasPassword: false })).toBe(
        'auth.password_confirmation.no_password',
    );
});
