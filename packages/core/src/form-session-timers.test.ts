// @vitest-environment jsdom
import { router, type Page, type VisitOptions } from '@inertiajs/core';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Component } from './contract.gen';
import { createFormSession, DRAFT_PAUSE, type FormSessionOptions } from './form-session';
import type { FormStore } from './form-store';
import { translator } from './i18n';
import { restoreDraft } from './remember';

const key = 'halogen:posts:1';
const record = { id: 1, title: 'Spring', body: 'Text', $version: '"v3"' };
const fields = [
    { component: 'TextInput', name: 'title', label: 'Title', required: false },
    { component: 'TextInput', name: 'body', label: 'Body', required: false },
] as Component[];
const endpoint = { method: 'patch', url: '/admin/posts/1' } as const;

// Stands in for the history entry that `router.remember` writes and `router.restore` reads.
let remembered: Map<string, unknown>;
let saves: { url: string; options: VisitOptions }[];
let stops: (() => void)[];

beforeEach(() => {
    vi.useFakeTimers();
    remembered = new Map();
    saves = [];
    stops = [];
    vi.spyOn(router, 'remember').mockImplementation((data, name = 'default') => void remembered.set(name, data));
    vi.spyOn(router, 'restore').mockImplementation((name = 'default') => remembered.get(name) as never);
    vi.spyOn(router, 'patch').mockImplementation((url, _, options) => {
        saves.push({ url: String(url), options: options as VisitOptions });
    });
});

afterEach(() => {
    for (const stop of stops) stop();
    if (vi.isFakeTimers()) vi.runOnlyPendingTimers();
    vi.restoreAllMocks();
    vi.useRealTimers();
});

function open(options: Partial<FormSessionOptions> = {}) {
    const session = createFormSession({
        components: fields,
        operation: 'edit',
        record,
        endpoint,
        t: translator({}),
        notify: vi.fn(),
        ...options,
    });
    const stop = session.subscribe(() => {});
    stops.push(stop);
    return { session, form: () => session.getSnapshot(), stop };
}

function type(session: FormStore, values: string[]) {
    for (const value of values) {
        session.setValue('title', value);
        vi.advanceTimersByTime(100);
    }
}

function fire(event: 'before' | 'success' | 'error' | 'clientVisit') {
    document.dispatchEvent(new CustomEvent(`inertia:${event}`, { cancelable: event === 'before', detail: {} }));
}

function hide(state: DocumentVisibilityState) {
    vi.spyOn(document, 'visibilityState', 'get').mockReturnValue(state);
    document.dispatchEvent(new Event('visibilitychange'));
}

const draft = (title: string) => ({ version: '"v3"', values: { title, body: 'Text' } });

function page(props: object): Page {
    return { component: 'Halogen/Resources/Edit', props, url: '/admin/posts/1/edit', version: null } as unknown as Page;
}

async function start(save: (typeof saves)[number]) {
    await save.options.onStart?.({} as never);
}

async function finish(save: (typeof saves)[number], landed?: Page) {
    if (landed) await save.options.onSuccess?.(landed);
    save.options.onFinish?.({} as never);
}

describe('the draft', () => {
    it('is remembered once for a burst of keys, when typing pauses', () => {
        const { session } = open({ draftKey: key });
        type(session, ['Spring i', 'Spring is', 'Spring iss']);
        expect(router.remember).not.toHaveBeenCalled();

        vi.advanceTimersByTime(DRAFT_PAUSE);
        expect(router.remember).toHaveBeenCalledTimes(1);
        expect(remembered.get(key)).toEqual(draft('Spring iss'));
    });

    it('writes nothing as the form opens, or for a form without a key', () => {
        open({ draftKey: key, draft: { title: 'Spring issue' } });
        const { session } = open();
        type(session, ['Spring i']);
        vi.runAllTimers();
        fire('before');
        expect(router.remember).not.toHaveBeenCalled();
    });

    it('is remembered before a visit, once', () => {
        const { session } = open({ draftKey: key });
        type(session, ['Spring i']);
        fire('before');
        expect(remembered.get(key)).toEqual(draft('Spring i'));

        fire('before');
        vi.runAllTimers();
        expect(router.remember).toHaveBeenCalledTimes(1);
    });

    it('is remembered when the page becomes hidden, and not when it shows', () => {
        const { session } = open({ draftKey: key });
        type(session, ['Spring i']);
        hide('visible');
        expect(router.remember).not.toHaveBeenCalled();

        hide('hidden');
        expect(remembered.get(key)).toEqual(draft('Spring i'));
        vi.runAllTimers();
        expect(router.remember).toHaveBeenCalledTimes(1);
    });

    it('writes nothing once the form is gone', () => {
        const { session, stop } = open({ draftKey: key });
        type(session, ['Spring i']);
        stop();
        fire('before');
        fire('success');
        hide('hidden');
        vi.runAllTimers();
        expect(router.remember).not.toHaveBeenCalled();
        expect(vi.getTimerCount()).toBe(0);
    });

    it("never writes over another page's entry after back or forward", () => {
        const { session } = open({ draftKey: key });
        type(session, ['Spring i']);
        window.dispatchEvent(new PopStateEvent('popstate', { state: { page: {} } }));
        vi.runAllTimers();
        expect(router.remember).not.toHaveBeenCalled();
    });

    it('is remembered past a link to a place on the page', () => {
        const { session } = open({ draftKey: key });
        type(session, ['Spring i']);
        window.dispatchEvent(new PopStateEvent('popstate', { state: null }));
        vi.runAllTimers();
        expect(remembered.get(key)).toEqual(draft('Spring i'));
    });

    it.each(['success', 'error', 'clientVisit'] as const)('takes the place of an older one after %s', (event) => {
        const { session } = open({ draftKey: key });
        type(session, ['Spring i']);
        vi.runAllTimers();
        remembered.set(key, draft('Spring'));
        fire(event);
        expect(remembered.get(key)).toEqual(draft('Spring i'));
    });

    it('is forgotten once nothing is unsaved', () => {
        const { session } = open({ draftKey: key });
        type(session, ['Spring i']);
        vi.runAllTimers();
        type(session, ['Spring']);
        vi.runAllTimers();
        expect(remembered.get(key)).toBeNull();
    });

    it('of what the user typed while a create ran goes to the edit page that the create opens', async () => {
        vi.spyOn(router, 'post').mockImplementation((url, _, options) => {
            saves.push({ url: String(url), options: options as VisitOptions });
        });
        const components = [...fields, { ...fields[0], name: 'password', type: 'password' }] as Component[];
        const resource = { slug: 'posts', recordRouteKeyName: 'id', form: { components } };
        const saved = { id: 1, title: 'Spring', body: 'As saved', $version: '"v1"' };
        const landed = page({ resource, record: saved });
        const create = () => {
            const { session } = open({
                components,
                operation: 'create',
                record: undefined,
                draftKey: 'halogen:posts:new',
            });
            session.setValue('title', 'Spring');
            session.submit('post', '/admin/posts');
            return { session, options: saves.at(-1)!.options };
        };

        create().options.onBeforeUpdate?.(landed);
        expect(restoreDraft(key, '"v1"'), 'the user typed nothing since').toBeUndefined();

        const { session, options } = create();
        session.setValue('title', 'Spring issue');
        session.setValue('password', 'correct horse');
        const locked = page({ resource: { ...resource, form: { components, locked: true } }, record: saved });
        options.onBeforeUpdate?.(locked);
        expect(restoreDraft(key, '"v1"'), 'the page locks its form').toBeUndefined();
        const fixed = components.map((field) => ({ ...field, disabledOn: ['edit'] }));
        options.onBeforeUpdate?.(page({ resource: { ...resource, form: { components: fixed } }, record: saved }));
        expect(restoreDraft(key, '"v1"'), 'the page locks the field').toBeUndefined();
        options.onBeforeUpdate?.({ ...landed, component: 'Halogen/Resources/View' });
        expect(restoreDraft(key, '"v1"'), 'the page holds no form').toBeUndefined();
        options.onBeforeUpdate?.(landed);
        const values = { title: 'Spring issue', body: 'As saved' };
        expect(restoreDraft(key, '"v1"')).toEqual(values);
        expect(remembered.has(key), 'the page has no entry in the history yet').toBe(false);
        await options.onSuccess?.(landed);
        options.onFinish?.({} as never);
        expect(remembered.get(key)).toEqual({ version: '"v1"', values });
    });

    it('is forgotten while a save runs, and remembered when the save fails', async () => {
        const { session } = open({ draftKey: key });
        type(session, ['Spring i']);
        vi.runAllTimers();
        session.submit('patch', endpoint.url);
        await start(saves[0]);
        expect(remembered.get(key)).toBeNull();

        // A session that expired lands back on the page with a danger toast.
        const expired = { ...page({}), flash: { toasts: [{ status: 'danger', title: 'Session expired' }] } };
        await finish(saves[0], expired as unknown as Page);
        expect(remembered.get(key)).toEqual(draft('Spring i'));
    });

    it('stays forgotten after a save', async () => {
        const { session, form } = open({ draftKey: key });
        type(session, ['Spring i']);
        vi.runAllTimers();
        session.submit('patch', endpoint.url);
        await start(saves[0]);
        await finish(saves[0], page({ record: { ...record, title: 'Spring i', $version: '"v4"' } }));
        vi.runAllTimers();
        expect(form().isDirty).toBe(false);
        expect(remembered.get(key)).toBeNull();
    });
});

describe('autosave', () => {
    const autosave = { delay: 1000 };

    it('does no work in a form that has none', () => {
        const { session, form } = open();
        type(session, ['Spring i', 'Spring is']);
        expect(vi.getTimerCount()).toBe(0);
        vi.runAllTimers();
        expect(saves).toEqual([]);
        expect(form().autosave).toBeNull();
    });

    it('saves once the delay since the last change ends', async () => {
        const { session, form } = open({ autosave });
        vi.runAllTimers();
        expect(saves, 'the form as it opens').toEqual([]);

        type(session, ['Spring i', 'Spring is']);
        vi.advanceTimersByTime(899);
        expect(saves).toEqual([]);
        vi.advanceTimersByTime(1);
        expect(saves.map(({ url }) => url)).toEqual(['/admin/posts/1?_autosave=1']);
        expect(form().autosave).toBe('saving');

        await start(saves[0]);
        await finish(saves[0], page({ record: { ...record, title: 'Spring is', $version: '"v4"' } }));
        expect(form().autosave).toBe('saved');
        vi.runAllTimers();
        expect(saves).toHaveLength(1);
    });

    it('leaves an excepted field alone after a save landed', async () => {
        const { session } = open({ autosave: { delay: 1000, except: new Set(['body']) } });
        type(session, ['Spring i']);
        session.submit('patch', endpoint.url);
        await start(saves[0]);
        await finish(saves[0], page({ record: { ...record, title: 'Spring i', $version: '"v4"' } }));
        session.setValue('body', 'Shared text');
        vi.runAllTimers();
        expect(saves).toHaveLength(1);
    });

    it('starts with neither a restored draft nor the fields it excepts', () => {
        const { session } = open({
            autosave: { delay: 1000, except: new Set(['body']) },
            draft: { title: 'Spring issue' },
        });
        session.setValue('body', 'Shared text');
        vi.runAllTimers();
        expect(saves).toEqual([]);

        type(session, ['Spring issues']);
        vi.runAllTimers();
        expect(saves).toHaveLength(1);
    });

    it("waits for the user's next change after it failed", async () => {
        const { session, form } = open({ autosave });
        type(session, ['Spring i']);
        vi.runAllTimers();
        await start(saves[0]);
        await saves[0].options.onError?.({ title: 'Too short.' });
        await finish(saves[0]);
        expect(form()).toMatchObject({ autosave: null, failure: null, errors: { title: 'Too short.' } });
        vi.runAllTimers();
        expect(saves).toHaveLength(1);

        type(session, ['Spring is']);
        vi.runAllTimers();
        expect(saves).toHaveLength(2);
    });

    it("failed once the server refuses it, whose answer the renderer's listener takes", async () => {
        const { session, form } = open({ autosave });
        type(session, ['Spring i']);
        vi.runAllTimers();
        await start(saves[0]);
        const response = { status: 401, data: '{"message":"Unauthenticated."}', headers: {} };
        expect(saves[0].options.onHttpException?.(response)).not.toBe(false);
        await finish(saves[0]);
        expect(form()).toMatchObject({ autosave: null, failure: 'refused' });
        expect(form().values.title).toBe('Spring i');
        expect(form().isDirty).toBe(true);
    });

    it('saves what the user typed while a save ran', async () => {
        const { session, form } = open({ autosave });
        type(session, ['Spring i']);
        vi.advanceTimersByTime(autosave.delay);
        await start(saves[0]);
        type(session, ['Spring is']);
        vi.advanceTimersByTime(autosave.delay);
        expect(saves, 'one save at a time').toHaveLength(1);

        await finish(saves[0], page({ record: { ...record, title: 'Spring i', $version: '"v4"' } }));
        expect(form().values.title).toBe('Spring is');
        vi.advanceTimersByTime(autosave.delay);
        expect(saves).toHaveLength(2);
    });

    it('drops its status when the user saves', () => {
        const { session, form } = open({ autosave });
        type(session, ['Spring i']);
        vi.advanceTimersByTime(autosave.delay);
        expect(form().autosave).toBe('saving');
        session.submit('patch', endpoint.url);
        expect(form().autosave).toBeNull();
    });

    it('saves nothing once the form is gone', () => {
        const { session, stop } = open({ autosave });
        type(session, ['Spring i']);
        stop();
        expect(vi.getTimerCount()).toBe(0);
        vi.runAllTimers();
        expect(saves).toEqual([]);
    });
});
