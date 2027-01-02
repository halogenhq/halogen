// @vitest-environment jsdom
import { router, type VisitOptions } from '@inertiajs/core';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import {
    actionsOf,
    actionUrl,
    createActionRun,
    linkedAction,
    opensModal,
    postRun,
    runBody,
    type ActionRunOptions,
    filledValues,
    startingLabels,
} from './action-run';
import type { Action, ActionItem } from './contract.gen';
import type { Translator } from './i18n';
import { onRetry } from './part-load-error';

const action = (name: string, rest: Partial<Action> = {}): Action => ({
    name,
    label: name,
    requiresConfirmation: false,
    ...rest,
});
const t = ((key: string) => key) as unknown as Translator;
const notify = vi.fn();
const runs = { slug: 'posts', t, notify };
const post = vi.spyOn(router, 'post');
const sent = () => post.mock.lastCall as unknown as [string, unknown, VisitOptions];

const page = (options: Partial<ActionRunOptions> = {}) =>
    createActionRun({ ...runs, resourceUrl: '/admin/posts', ...options });

beforeEach(() => {
    post.mockImplementation(() => {});
});

afterEach(() => vi.clearAllMocks());

describe('createActionRun', () => {
    it('runs an action without a modal at its endpoint, and tells which runs', () => {
        const session = page({ defaults: { only: ['table'] } });
        const listener = vi.fn();
        session.subscribe(listener);
        const onSuccess = vi.fn();
        session.run(action('publish'), '/admin/posts/7/actions/publish', null, { version: '"v3"', onSuccess });
        const [url, body, visit] = sent();
        expect(url).toBe('/admin/posts/7/actions/publish');
        expect(visit.headers).toEqual({ 'If-Match': '"v3"' });
        expect(body).toEqual({});
        expect(visit.only).toEqual(['table']);
        expect(session.getSnapshot().running).toBe('/admin/posts/7/actions/publish');

        visit.onSuccess?.({ props: {}, flash: {} } as never, undefined as never);
        visit.onFinish?.({} as never);
        expect(onSuccess).toHaveBeenCalledOnce();
        expect(session.getSnapshot().running).toBeNull();
        expect(listener).toHaveBeenCalledTimes(2);
    });

    it('has run once the browser leaves for its file, and not on the answer of an updated server', () => {
        const onSuccess = vi.fn();
        const leave = (versionChange: boolean) =>
            document.dispatchEvent(
                new CustomEvent('inertia:location', {
                    detail: { url: new URL('http://localhost/file'), versionChange },
                }),
            );
        page().run(action('statements'), '/admin/posts/bulk-actions/statements', null, { onSuccess });
        leave(true);
        expect(onSuccess).not.toHaveBeenCalled();
        leave(false);
        const [, , visit] = sent();
        visit.onFinish?.({} as never);
        leave(false);
        expect(onSuccess).toHaveBeenCalledOnce();
    });

    it('opens the modal of an action that has one, whose action stays as it closes', () => {
        const onOpen = vi.fn();
        const session = page({ onOpen });
        const remove = action('delete', { requiresConfirmation: true });
        session.run(remove, '/admin/posts/7/actions/delete', null, { key: '7' });
        expect(post).not.toHaveBeenCalled();
        expect(onOpen).toHaveBeenCalledExactlyOnceWith(remove);
        const opened = { action: remove, url: '/admin/posts/7/actions/delete', options: { key: '7' } };
        expect(session.getSnapshot()).toEqual({ opened, opening: 1, open: true, running: null });
        session.setOpen(false);
        expect(session.getSnapshot()).toEqual({ opened, opening: 1, open: false, running: null });
    });

    it('is another opening each time, which loads the code that failed again', () => {
        const session = page();
        const reset = vi.fn();
        const publish = action('publish', { requiresConfirmation: true });
        session.run(publish, '/admin/posts/7/actions/publish', null);
        onRetry(reset);
        session.run(publish, '/admin/posts/7/actions/publish', null);
        expect(reset).toHaveBeenCalledOnce();
        expect(session.getSnapshot()).toMatchObject({ opening: 2, open: true });
    });

    it('opens the record action that a link names, once the page authorizes it, and no other', () => {
        const publish = action('publish');
        const session = page({
            deepLinks: [
                { group: [publish, action('edit')] } as unknown as ActionItem,
                action('sync', { resourceAction: true }),
            ],
        });
        const link = { action: 'publish', record: 'a/b', records: [], versions: {}, version: '"v3"' };
        expect(session.openLink({ ...link, record: null }), 'without a record').toBe(false);
        expect(session.openLink({ ...link, action: 'edit' }), 'which leads to a page').toBe(false);
        expect(session.openLink({ ...link, action: 'sync' }), 'which runs on no record').toBe(false);
        expect(session.openLink({ ...link, action: 'archive' }), 'which the page lacks').toBe(false);
        expect(session.getSnapshot().opened).toBeNull();

        expect(session.openLink(link)).toBe(true);
        expect(post, 'a link runs nothing').not.toHaveBeenCalled();
        expect(session.getSnapshot()).toMatchObject({
            opened: {
                action: { name: 'publish', requiresConfirmation: true },
                url: '/admin/posts/a%2Fb/actions/publish',
                options: { authorize: true, key: 'a/b', version: '"v3"' },
            },
            open: true,
        });
    });
});

describe('postRun', () => {
    it("shows an optimistic run's outcome at once, and its refusal as a toast over the page", async () => {
        const optimistic = () => undefined;
        const onProcessing = vi.fn();
        postRun({}, '/admin/posts/7/actions/approve', runs, { optimistic }, { onProcessing });
        await vi.waitFor(() => expect(post).toHaveBeenCalledOnce());
        const [, , visit] = sent();
        expect(visit.optimistic).toBe(optimistic);
        expect(onProcessing, 'nothing waits for it').not.toHaveBeenCalled();
        expect(visit.onHttpException?.({ status: 403, data: {}, headers: {} } as never)).toBe(false);
        expect(notify).toHaveBeenCalledOnce();
        expect(
            visit.onHttpException?.({ status: 401, data: {}, headers: {} } as never),
            'an ended session',
        ).toBeUndefined();
        expect(notify).toHaveBeenCalledOnce();
    });

    it('keeps a run that flashed a refusal from its success', () => {
        const onSuccess = vi.fn();
        postRun({}, '/admin/posts/7/actions/publish', runs, { onSuccess });
        const refused = { props: {}, flash: { toasts: [{ status: 'danger', title: 'Not yet' }] } };
        sent()[2].onSuccess?.(refused as never, undefined as never);
        expect(onSuccess).not.toHaveBeenCalled();
    });

    it('shows the errors of a run without a form as toasts', () => {
        postRun({}, '/admin/posts/7/actions/replicate', runs, {});
        sent()[2].onError?.({ slug: 'The slug has already been taken.' });
        expect(notify).toHaveBeenCalledExactlyOnceWith({
            status: 'danger',
            title: 'The slug has already been taken.',
        });
    });
});

describe('what a run posts', () => {
    it("posts a bulk action's selection beside its input", () => {
        expect(runBody(undefined, { note: 'x' })).toEqual({ note: 'x' });
        expect(runBody({ keys: ['1'] }, { note: 'x' })).toEqual({ keys: ['1'], input: { note: 'x' } });
    });
});

describe('the rules of an action', () => {
    it('opens a modal for what the action asks or shows', () => {
        expect(opensModal(action('publish'))).toBe(false);
        for (const asks of [
            { requiresConfirmation: true },
            { inModal: true },
            { recordModal: true },
            { modalContent: [{}] },
        ])
            expect(opensModal(action('publish', asks as Partial<Action>)), JSON.stringify(asks)).toBe(true);
        const confirmed = action('delete', { requiresConfirmation: true });
        expect(linkedAction(confirmed)).toBe(confirmed);
        expect(linkedAction(action('publish')).requiresConfirmation).toBe(true);
    });

    it("runs at the record's endpoint, the resource's, or the page that it shows in a modal", () => {
        const [record, resource] = ['/admin/posts/7', '/admin/posts'];
        expect(actionUrl(action('publish'), {}, record, resource)).toBe('/admin/posts/7/actions/publish');
        const sync = action('sync', { resourceAction: true });
        expect(actionUrl(sync, {}, record, resource)).toBe('/admin/posts/actions/sync');
        const view = action('view', { inModal: true });
        expect(actionUrl(view, { view: { url: '/admin/posts/7' } }, record)).toBe('/admin/posts/7');
    });

    it('lists the actions of nested groups', () => {
        const items = [action('a'), { group: [action('b'), { group: [action('c')] }] }] as unknown as ActionItem[];
        expect(actionsOf(items).map(({ name }) => name)).toEqual(['a', 'b', 'c']);
    });
});

it("fills a modal's form with the values of `fill`, and the other fields with their defaults", () => {
    const components = [
        { component: 'TextInput', name: 'title', label: 'Title', required: false, default: 'Untitled' },
        { component: 'TextInput', name: 'note', label: 'Note', required: false, default: 'None' },
    ] as Parameters<typeof filledValues>[0];
    expect(filledValues(components, { title: null, other: 1 })).toEqual({ title: null, note: 'None' });
});

it('labels the choices of `fill` by the modal, and those of the defaults by the action', () => {
    const open = action('open', {
        optionLabels: { month: '12/2026', venue: 'Hanoi', 'slots.room': [{ value: '1', label: 'Hall' }] },
    });
    expect(startingLabels(open)).toEqual(open.optionLabels);
    const modal = { fill: { venue: 7, slots: [] }, optionLabels: {} };
    expect(startingLabels(open, modal)).toEqual({ month: '12/2026' });
    expect(startingLabels(open, { ...modal, optionLabels: { venue: 'Hue' } })).toEqual({
        month: '12/2026',
        venue: 'Hue',
    });
    expect(startingLabels(action('publish'))).toEqual({});
});
