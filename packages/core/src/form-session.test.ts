import {
    http,
    HttpNetworkError,
    HttpResponseError,
    router,
    type HttpRequestConfig,
    type HttpResponse,
    type Page,
    type VisitOptions,
} from '@inertiajs/core';
import { announce } from '@ui-sdk/core';
import { createValidator, type ValidationConfig } from 'laravel-precognition';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Component, FormAction, Operation, SaveButton } from './contract.gen';
import { optionParent } from './form-around';
import { isHidden } from './form-layout';
import { createFormSession, type FormSessionOptions } from './form-session';
import { changeField, leaveField } from './form-store';
import { translator } from './i18n';
import { itemKeys, listEdits } from './list-fields';
import { endSession } from './session-ended';
import { shownPanel } from './toast';
import { isVisitingConfirmation } from './writes';

const inFlight = vi.hoisted(() => ({ writing: false, visiting: false, listeners: new Set<() => void>() }));

vi.mock('./writes', async (original) => ({
    ...(await original<typeof import('./writes')>()),
    isWriting: () => inFlight.writing,
    isVisiting: () => inFlight.visiting,
    subscribeToVisits: (listener: () => void) => {
        inFlight.listeners.add(listener);
        return () => inFlight.listeners.delete(listener);
    },
}));

vi.mock('@ui-sdk/core', async (original) => ({
    ...(await original<typeof import('@ui-sdk/core')>()),
    announce: vi.fn(),
}));

vi.mock('./session-ended', () => ({ endSession: vi.fn() }));

vi.mock('./toast', async (original) => ({ ...(await original<typeof import('./toast')>()), shownPanel: vi.fn() }));

type FakeValidator = {
    validate: ReturnType<typeof vi.fn>;
    defaults: ReturnType<typeof vi.fn>;
};

const precognition = vi.hoisted(() => ({ created: [] as FakeValidator[] }));

vi.mock('laravel-precognition', async (original) => ({
    ...(await original<typeof import('laravel-precognition')>()),
    createValidator: vi.fn(() => {
        const listeners: Record<string, (() => void)[]> = {};
        const validator = {
            validate: vi.fn(),
            defaults: vi.fn(),
            setErrors: vi.fn(),
            errors: () => ({}),
            validating: () => false,
            on(event: string, listener: () => void) {
                (listeners[event] ??= []).push(listener);
                return validator;
            },
        };
        precognition.created.push(validator);
        return validator;
    }),
}));

type Visit = { method: 'post' | 'patch'; url: string; data: Record<string, unknown>; options: VisitOptions };
type Ask = {
    config: HttpRequestConfig;
    answer: (body: object) => Promise<void>;
    refuse: (status: number, message: string, errors?: Record<string, string[]>) => Promise<void>;
    drop: () => Promise<void>;
};

let visits: Visit[] = [];
let asked: Ask[] = [];
const stops: (() => void)[] = [];
const notify = vi.fn();
const t = translator({});

// The answers settle through a chain of `then`, `catch` and `finally`.
async function settled() {
    for (let tick = 0; tick < 10; tick++) await Promise.resolve();
}

beforeEach(() => {
    visits = [];
    asked = [];
    precognition.created = [];
    vi.mocked(createValidator).mockClear();
    inFlight.writing = false;
    inFlight.visiting = false;
    vi.stubGlobal('navigator', { onLine: true });
    const visit = (method: Visit['method']) => (url: unknown, data: unknown, options: unknown) => {
        visits.push({
            method,
            url: String(url),
            data: data as Record<string, unknown>,
            options: options as VisitOptions,
        });
    };
    vi.spyOn(router, 'post').mockImplementation(visit('post'));
    vi.spyOn(router, 'patch').mockImplementation(visit('patch'));
    vi.spyOn(http, 'getClient').mockReturnValue({
        request: (config: HttpRequestConfig) =>
            new Promise<HttpResponse>((resolve, reject) => {
                asked.push({
                    config,
                    answer: async (body) => {
                        resolve({ status: 200, data: JSON.stringify(body), headers: {} });
                        await settled();
                    },
                    refuse: async (status, message, errors) => {
                        const response = { status, data: JSON.stringify({ message, errors }), headers: {} };
                        reject(new HttpResponseError('Failed', response));
                        await settled();
                    },
                    drop: async () => {
                        reject(new HttpNetworkError('dropped'));
                        await settled();
                    },
                });
            }),
    });
});

afterEach(() => {
    for (const stop of stops.splice(0)) stop();
    if (vi.isFakeTimers()) vi.runOnlyPendingTimers();
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
    vi.useRealTimers();
    notify.mockReset();
    vi.mocked(endSession).mockReset();
});

function text(name: string, props: object = {}): Component {
    return { component: 'TextInput', name, label: name, required: false, ...props } as Component;
}

function open(options: Partial<FormSessionOptions> & { components: Component[] }) {
    const session = createFormSession({ operation: 'create', t, notify, ...options });
    const listener = vi.fn();
    stops.push(session.subscribe(listener));
    return { session, form: () => session.getSnapshot(), listener };
}

function page(props: object, flash: object = {}): Page {
    return {
        component: 'Halogen/Resources/Edit',
        props,
        url: '/admin/posts/1/edit',
        version: null,
        flash,
    } as unknown as Page;
}

// What Inertia's router calls of a visit's callbacks as it lands.
async function land(visit: Visit, landed: Page) {
    visit.options.onStart?.({} as never);
    await visit.options.onSuccess?.(landed);
    visit.options.onFinish?.({} as never);
    await settled();
}

function drop(visit: Visit) {
    visit.options.onStart?.({} as never);
    visit.options.onNetworkError?.(new Error('dropped'));
    visit.options.onFinish?.({} as never);
}

const ifMatchOf = (visit: Visit) => visit.options.headers?.['If-Match'];

const live = { url: '/admin/meetups/form-state', action: 'create' } as const;
const meetup = [text('venue', { live: {} }), text('capacity', { type: 'number' }), text('notes')];

describe('a form session', () => {
    it("starts from the record's values, and a draft's over them shows as unsaved", () => {
        const fields = [text('title'), text('slug', { deriveFrom: { field: 'title', using: 'slug' } })];
        expect(
            open({ components: fields, operation: 'edit', record: { title: 'Hi', slug: 'hi' } }).form(),
        ).toMatchObject({
            values: { title: 'Hi', slug: 'hi' },
            isDirty: false,
        });
        const drafted = open({ components: fields, draft: { title: 'Hello World' } }).form();
        expect(drafted.values).toEqual({ title: 'Hello World', slug: 'hello-world' });
        expect(drafted.isDirty).toBe(true);
    });

    it('writes a value and the fields that still follow it', () => {
        const { session, form } = open({
            components: [text('title'), text('slug', { deriveFrom: { field: 'title', using: 'slug' } })],
        });
        session.setValue('title', 'Hello World');
        expect(form().values.slug).toBe('hello-world');
        session.setValue('slug', 'mine');
        session.setValue('title', 'Other');
        expect(form().values).toEqual({ title: 'Other', slug: 'mine' });
    });

    it('keeps its snapshot until something changes, and tells of the options that it shows', () => {
        const components = [text('title')];
        const { session, listener } = open({ components });
        const first = session.getSnapshot();
        expect(session.getSnapshot()).toBe(first);
        const endpoint = { method: 'post', url: '/admin/posts' } as const;
        session.setOptions({ components, operation: 'create', endpoint, t, notify });
        listener.mockClear();
        const opened = session.getSnapshot();
        session.setOptions({ components, operation: 'create', endpoint: { ...endpoint }, t, notify });
        expect(listener).not.toHaveBeenCalled();
        expect(session.getSnapshot()).toBe(opened);

        session.setOptions({
            components: [text('title'), text('slug')],
            operation: 'create',
            endpoint,
            t,
            notify,
        });
        expect(listener).toHaveBeenCalledOnce();
        expect(session.getSnapshot().fields).toHaveLength(2);
    });

    it("keeps a field's snapshot until the field changes", () => {
        const filled = { op: 'filled', field: 'title' } as const;
        const { session } = open({
            components: [text('title'), text('slug', { visibleWhen: filled }), text('notes')],
        });
        const before = ['title', 'slug', 'notes'].map(session.getField);
        expect(before[1].state.hidden).toBe(true);
        session.setValue('title', 'H');
        const after = ['title', 'slug', 'notes'].map(session.getField);
        expect(after[0]).toMatchObject({ value: 'H' });
        expect(after[1].state.hidden).toBe(false);
        expect(after[2]).toBe(before[2]);

        session.setValue('title', 'He');
        expect(session.getField('slug')).toBe(after[1]);
        session.setErrors({ notes: 'Required' });
        expect(session.getField('notes').error).toBe('Required');
        expect(session.getField('slug')).toBe(after[1]);
    });

    it("shows the page's errors until its own name the same field", () => {
        const { session, form } = open({ components: [text('title')], errors: { title: 'Invalid' } });
        expect(form().errors).toEqual({ title: 'Invalid' });
        session.setErrors({ title: 'Required' });
        expect(form().errors).toEqual({ title: 'Required' });
    });
});

describe("a changed field's error", () => {
    const errors = { title: 'Required', slug: 'Required', notes: 'Too short' };
    const post = [text('title'), text('slug', { deriveFrom: { field: 'title', using: 'slug' } }), text('notes')];

    it('goes, with the errors of the fields that follow it, and leaves the others', () => {
        const { session, form } = open({ components: post });
        session.setErrors(errors);
        session.setValue('title', '');
        expect(form().errors).toEqual(errors);
        session.setValue('title', 'Hello');
        expect(form().values.slug).toBe('hello');
        expect(form().errors).toEqual({ notes: 'Too short' });
    });

    it('goes where the page brought it, until the page brings another', () => {
        const options = { components: post, operation: 'create', t, notify } as const;
        const { session, form } = open({ ...options, errors });
        session.setValue('notes', 'Longer');
        session.setOptions({ ...options, errors: { ...errors } });
        expect(form().errors).toEqual({ title: 'Required', slug: 'Required' });
        session.setOptions({ ...options, errors: { notes: 'Too long' } });
        expect(form().errors).toEqual({ notes: 'Too long' });
    });

    it('stays until the answer for a field that the server validates as the user leaves it', () => {
        const components = [text('title', { liveValidation: true })];
        const { session, form } = open({ components, endpoint: { method: 'post', url: '/admin/posts' } });
        session.setErrors({ title: 'Required' });
        session.setValue('title', 'Hello');
        expect(form().errors).toEqual({ title: 'Required' });
        const modal = open({ components, endpoint: { method: 'post', url: '/x', wrap: (input) => ({ input }) } });
        modal.session.setErrors({ title: 'Required' });
        modal.session.setValue('title', 'Hello');
        expect(modal.form().errors).toEqual({});
    });

    it("goes in the locale that the user types in, and leaves the other locales'", () => {
        const { session, form } = open({
            components: [text('title', { translatable: true })],
            locales: {
                available: [
                    { code: 'en', label: 'English' },
                    { code: 'vi', label: 'Vietnamese' },
                ],
                active: 'en',
            },
        });
        session.setErrors({ 'title.en': 'Required', 'title.vi': 'Required' });
        session.setValue('title', 'Hello');
        expect(form().errors).toEqual({ 'title.vi': 'Required' });
    });

    it("goes for an item's field alone, and moves with the item", () => {
        const list = { component: 'Repeater', name: 'speakers', label: 'Speakers', required: false };
        const { session, form } = open({
            components: [{ ...list, children: [text('name'), text('role')] }] as Component[],
            record: { speakers: [{ name: '' }, { name: '' }] },
        });
        const first = { 'speakers.0.name': 'Required', 'speakers.0.role': 'Required' };
        session.setErrors({ speakers: 'Too few', ...first, 'speakers.1.name': 'Taken' });
        session.item('speakers', 0).setValue('name', 'An');
        expect(form().errors).toEqual({ 'speakers.0.role': 'Required', 'speakers.1.name': 'Taken' });
        session.moveItems('speakers', [1, 0], () => {});
        expect(form().errors).toEqual({ 'speakers.1.role': 'Required', 'speakers.0.name': 'Taken' });
        session.moveItems('speakers', [1], () => {});
        expect(form().errors).toEqual({ 'speakers.0.role': 'Required' });
    });
});

describe('what an item reads of the forms around it', () => {
    const online = (field: string) => ({ op: 'isTrue', field });
    const seats = {
        component: 'Repeater',
        name: 'seats',
        label: 'Seats',
        required: false,
        children: [text('row', { disabledWhen: online('../../online') })],
    };
    const meetup = {
        components: [
            text('title', { translatable: true }),
            { component: 'Toggle', name: 'online', label: 'Online', required: false },
            {
                component: 'Repeater',
                name: 'rooms',
                label: 'Rooms',
                required: false,
                children: [
                    text('floor', { hiddenWhen: online('../online') }),
                    text('note', { requiredWhen: { op: 'eq', field: '../title', value: 'Rust' } }),
                    { component: 'Section', heading: 'Seats', visibleWhen: online('../online'), children: [seats] },
                ],
            },
        ] as unknown as Component[],
        operation: 'edit',
        record: { title: { en: 'Rust', vi: 'Go' }, online: false, rooms: [{ seats: [{}] }] },
        locales: {
            available: [
                { code: 'en', label: 'English' },
                { code: 'vi', label: 'Vietnamese' },
            ],
            active: 'vi',
        },
    } satisfies Partial<FormSessionOptions>;

    it('settles its conditions, and those of an item in it, over what the forms submit', () => {
        const { session } = open(meetup);
        const room = session.item('rooms', 0);
        const seat = room.item('seats', 0);
        const section = meetup.components[2] as { children: Component[] };
        const states = () => [
            room.getField('floor').state.hidden,
            isHidden(section.children[2], room, 'edit'),
            seat.getField('row').state.disabled,
        ];
        expect(states()).toEqual([false, true, false]);
        expect(room.getField('note').state.required).toBe(true);
        session.setValue('online', true);
        expect(states()).toEqual([true, false, true]);
    });

    it('settles again only once something that it reads changes', () => {
        const { session } = open(meetup);
        const { states } = session.item('rooms', 0).getSnapshot();
        session.setErrors({ online: 'Required' });
        expect(session.item('rooms', 0).getSnapshot().states).toBe(states);
        session.setValue('online', true);
        expect(session.item('rooms', 0).getSnapshot().states).not.toBe(states);
    });

    it('finds the field that its options depend on, and its label', () => {
        const { session } = open(meetup);
        const seat = session.item('rooms', 0).item('seats', 0);
        expect(optionParent(seat.getSnapshot(), '../../online')).toEqual({ value: false, label: 'Online' });
        expect(optionParent(seat.getSnapshot(), 'row')).toEqual({ value: '', label: 'row' });
    });
});

describe('an entry with HTML', () => {
    const entry = (props: object = {}) =>
        ({ component: 'TextEntry', name: 'bio', label: 'Bio', ...props }) as Component;
    const html = entry({ html: true });
    const section = (children: Component[]) => ({ component: 'Section', heading: 'Bio', children }) as Component;
    const repeated = (children: Component[]) =>
        ({ component: 'RepeatableEntry', name: 'people', label: 'People', columns: {}, children }) as Component;
    const record = { bio: '<b>Ada</b>', speakers: [{ bio: '<b>Ada</b>' }] };

    it('keeps it over the entry states of the server alone', () => {
        const components = [text('title'), section([html]), repeated([html])];
        expect(open({ components, record, entryStatesOn: 'edit' }).form().components).toBe(components);
        const shown = open({ components, record }).form().components;
        expect(shown).toEqual([text('title'), section([entry()]), repeated([entry()])]);
        expect(shown[0]).toBe(components[0]);
    });

    it('shows text beside a field of its name that shows on the page of its record', () => {
        const drawn = (field: object, entryStatesOn: Operation, shown = html) =>
            open({ components: [text('bio', field), shown], operation: 'view', record, entryStatesOn }).form()
                .components[1];
        expect(drawn({}, 'edit')).toEqual(entry());
        expect(drawn({ hiddenOn: ['edit'] }, 'edit')).toBe(html);
        expect(drawn({}, 'view')).toBe(html);
        const hidden = { hiddenOn: ['edit'] };
        expect(drawn(hidden, 'edit', entry({ html: true, ...hidden }))).toEqual(entry(hidden));
    });

    it('keeps it beside a field of its name where the server rendered it', () => {
        const components = [text('bio'), html];
        const shown = (rendered: Record<string, string>) =>
            open({ components, record: { ...record, $html: rendered }, entryStatesOn: 'edit' }).form().components;
        expect(shown({ bio: 'Ada' })).toBe(components);
        expect(shown({ title: 'Ada' })).toEqual([text('bio'), entry()]);
    });

    it('sends what the field holds, not what the entry shows', () => {
        const { form } = open({
            components: [text('bio'), html],
            record: { bio: '*Ada*', $html: { bio: '<em>Ada</em>' } },
            entryStatesOn: 'edit',
        });
        expect(form().submitted).toEqual({ bio: '*Ada*' });
    });

    it('shows text in an item and in a related record, whatever the form holds', () => {
        const holding = (children: Component[]) =>
            [
                { component: 'Repeater', name: 'speakers', label: 'Speakers', children },
                {
                    component: 'Builder',
                    name: 'parts',
                    label: 'Parts',
                    blocks: [{ name: 'talk', label: 'Talk', children }],
                },
                { component: 'Group', relationship: { name: 'host', label: 'Host', key: 'id' }, children },
            ] as Component[];
        const { session, form } = open({ components: holding([html]), record, entryStatesOn: 'edit' });
        expect(form().components).toEqual(holding([entry()]));
        expect(session.item('speakers', 0).getSnapshot().components).toEqual([entry()]);
    });
});

describe("a related record's store", () => {
    const customer = {
        component: 'Group',
        relationship: { name: 'customer', key: 'id', label: 'Customer' },
        visibleWhen: { op: 'isTrue', field: 'known' },
        children: [
            text('name', { live: {} }),
            { component: 'Section', heading: 'Contact', children: [text('email'), text('phone', { nullable: true })] },
        ],
    };
    const order = {
        components: [
            text('email'),
            { component: 'Toggle', name: 'known', label: 'Known', required: false },
            customer,
        ] as unknown as Component[],
        operation: 'edit',
        record: { email: 'shop@example.com', known: true, customer: { id: 7, name: 'Ada', email: 'ada@example.com' } },
    } as const;

    it('shows the record as a form of its own, whose names are not those of the form around it', () => {
        const { session, form } = open(order);
        expect(form().fields.map(({ name }) => name)).toEqual(['email', 'known', 'customer']);
        const record = session.related('customer');
        expect(session.related('customer')).toBe(record);
        expect(record.getSnapshot().values).toEqual({ id: 7, name: 'Ada', email: 'ada@example.com', phone: null });
        record.setValue('email', 'ada@lovelace.dev');
        expect(form().values).toMatchObject({
            email: 'shop@example.com',
            customer: { id: 7, email: 'ada@lovelace.dev' },
        });
    });

    it('submits nothing while the conditions of its layout hide it', () => {
        const { session, form } = open(order);
        session.setValue('known', false);
        expect(form().submitted).toEqual({ email: 'shop@example.com', known: false });
    });

    it('starts blank without a record, and names its fields to the server by their paths', async () => {
        const { session } = open({ ...order, operation: 'create', record: undefined, live });
        const record = session.related('customer');
        expect(record.getSnapshot().values).toEqual({ name: '', email: '', phone: null });
        session.setErrors({ 'customer.email': 'Taken' });
        expect(record.getField('email').error).toBe('Taken');
        expect(session.getField('email').error).toBeUndefined();
        record.updateState('name');
        expect(asked[0].config.data).toMatchObject({ field: 'customer.name' });
        await asked[0].answer({ state: { 'customer.phone': '1' }, fields: { 'customer.email': { disabled: true } } });
        expect(record.getSnapshot().values.phone).toBe('1');
        expect(record.getField('email').state.disabled).toBe(true);
    });
});

describe("an item's store", () => {
    const person = [
        text('name', { live: {} }),
        text('handle', { deriveFrom: { field: 'name', using: 'slug' } }),
        text('bio', { visibleWhen: { op: 'filled', field: 'name' } }),
    ];
    const speakers = {
        component: 'Repeater',
        name: 'speakers',
        label: 'Speakers',
        required: false,
        children: person,
    };
    const sections = {
        component: 'Builder',
        name: 'sections',
        label: 'Sections',
        required: false,
        blocks: [
            { name: 'talk', label: 'Talk', children: [text('title'), speakers] },
            { name: 'break', label: 'Break', children: [text('minutes')] },
        ],
    };
    const record = {
        speakers: [{ name: 'Ada' }, { name: 'Grace' }],
        sections: [
            { type: 'talk', data: { title: 'Lifetimes', speakers: [{ name: 'Ada' }] } },
            { type: 'break', data: { minutes: '10' } },
            { type: 'talk', data: { title: 'Pinning', speakers: [] } },
        ],
    };
    const lists = {
        components: [speakers, sections] as unknown as Component[],
        operation: 'edit',
        record,
    } as const;

    it('is one per item, and shows the item as a form of its own', () => {
        const { session } = open(lists);
        const grace = session.item('speakers', 1);
        expect(session.item('speakers', 1)).toBe(grace);
        expect(grace.getSnapshot()).toMatchObject({
            values: { name: 'Grace', handle: '', bio: '' },
            siblings: [{ name: 'Ada' }],
            isEditing: false,
        });
        expect(grace.getSnapshot().fields.map(({ name }) => name)).toEqual(['name', 'handle', 'bio']);
        const pinning = session.item('sections', 2).getSnapshot();
        expect(pinning.values.title).toBe('Pinning');
        expect(pinning.siblings).toMatchObject([{ title: 'Lifetimes' }]);
    });

    it('keeps the snapshots of the items and of the fields that a write leaves alone', () => {
        const { session, form } = open(lists);
        const [ada, grace] = [session.item('speakers', 0), session.item('speakers', 1)];
        const [name, bio, other] = [grace.getField('name'), grace.getField('bio'), ada.getField('name')];
        grace.setValue('name', 'Grace Hopper');
        expect(grace.getField('name')).not.toBe(name);
        expect(grace.getField('bio')).toBe(bio);
        expect(ada.getField('name')).toBe(other);
        expect(form().values.speakers).toMatchObject([{ name: 'Ada' }, { name: 'Grace Hopper' }]);
        grace.setValue('name', '');
        expect(grace.getField('bio').state.hidden).toBe(true);
        expect(ada.getField('bio').state.hidden).toBe(false);
    });

    it('writes an item of a list in a block, whose fields derive from each other', () => {
        const { session, form } = open(lists);
        const speaker = session.item('sections', 0).item('speakers', 0);
        const pause = (form().values.sections as object[])[1];
        speaker.setValue('name', '');
        speaker.setValue('name', 'Ada Lovelace');
        expect((form().values.sections as object[])[0]).toEqual({
            type: 'talk',
            data: {
                title: 'Lifetimes',
                speakers: [{ name: 'Ada Lovelace', handle: 'ada-lovelace', bio: '' }],
            },
        });
        expect((form().values.sections as object[])[1]).toBe(pause);
    });

    it('names its fields to the server by their paths, and reads what comes back by theirs', async () => {
        const { session } = open({
            ...lists,
            live,
            endpoint: { method: 'patch', url: '/admin/meetups/1' },
        });
        const speaker = session.item('sections', 0).item('speakers', 0);
        speaker.updateState('name');
        expect(asked[0].config.data).toMatchObject({ field: 'sections.0.data.speakers.0.name' });
        await asked[0].answer({ fields: { 'sections.0.data.speakers.0.bio': { disabled: true } } });
        expect(speaker.getField('bio').state.disabled).toBe(true);
        expect(session.item('speakers', 0).getField('bio').state.disabled).toBe(false);

        const onValid = vi.fn();
        speaker.validate(['name', 'bio'], onValid);
        const { validate } = precognition.created[0];
        expect(validate.mock.calls[0][0].only).toEqual([
            'sections.0.data.speakers.0.name',
            'sections.0.data.speakers.0.bio',
        ]);
        speaker.validateField('name');
        expect(validate).toHaveBeenCalledOnce();

        session.setErrors({ 'sections.0.data.speakers.0.name': 'Taken' });
        expect(speaker.getField('name').error).toBe('Taken');
        expect(session.item('speakers', 0).getField('name').error).toBeUndefined();
    });

    it("gives an item's field the value and the patch that a live field's answer names by its path", async () => {
        const { session } = open({ ...lists, live });
        const [lifetimes, pinning] = [session.item('sections', 0), session.item('sections', 2)];
        const other = lifetimes.getField('title');
        const options = [{ value: 'pinning', label: 'Pinning' }];
        pinning.updateState('title');
        await asked[0].answer({
            state: { 'sections.2.data.title': 'Pinning in practice' },
            fields: { 'sections.2.data.title': { required: true, disabled: true, options } },
        });
        expect(pinning.getField('title')).toEqual({
            value: 'Pinning in practice',
            state: { hidden: false, required: true, disabled: true },
            error: undefined,
            patch: { required: true, disabled: true, options },
        });
        expect(lifetimes.getField('title')).toBe(other);
    });

    it('is disabled with its list, and has no fields once the item is gone', () => {
        const { session } = open({
            ...lists,
            components: [{ ...speakers, disabledOn: ['edit'] }] as unknown as Component[],
        });
        const grace = session.item('speakers', 1);
        expect(grace.getField('name').state.disabled).toBe(true);
        session.setValue('speakers', []);
        expect(grace.getSnapshot()).toMatchObject({ values: {}, siblings: [] });
        expect(grace.getField('name').value).toBeUndefined();
        grace.setValue('name', 'Late');
        expect(session.getField('speakers').value).toEqual([]);
    });
});

describe("a session's live fields", () => {
    it('sends a change once its value has stopped changing', () => {
        vi.useFakeTimers();
        const { session } = open({ components: meetup, live });
        session.setValue('venue', 'To');
        session.updateState('venue', 500);
        session.setValue('venue', 'Toong');
        session.updateState('venue', 500);
        expect(asked).toHaveLength(0);
        vi.advanceTimersByTime(500);
        expect(asked.map(({ config }) => config.data)).toEqual([
            { action: 'create', key: undefined, field: 'venue', state: { venue: 'Toong', capacity: null, notes: '' } },
        ]);
    });

    it('drops an answer that a later change overtook, and keeps what the user edited since', async () => {
        const { session, form } = open({ components: meetup, live });
        session.updateState('venue');
        session.updateState('venue');
        session.setValue('capacity', 30);
        await asked[1].answer({ state: { capacity: 120, notes: 'Bring a badge' } });
        await asked[0].answer({ state: { notes: 'Stale' } });
        expect(form().values).toMatchObject({ capacity: 30, notes: 'Bring a badge' });
    });

    it("keeps a field's change that still waits when another field changes", async () => {
        vi.useFakeTimers();
        const { session, form } = open({ components: meetup, live });
        session.setValue('venue', 'Toong');
        session.updateState('venue', 500);
        session.updateState('capacity');
        expect(asked.map(({ config }) => config.data)).toMatchObject([
            { field: 'capacity', state: { venue: 'Toong' } },
        ]);
        await asked[0].answer({});
        vi.advanceTimersByTime(500);
        expect(asked[1].config.data).toMatchObject({ field: 'venue' });
        await asked[1].answer({ state: { capacity: 120 } });
        expect(form().values).toMatchObject({ capacity: 120 });
    });

    it("sends a field's change once another field's is answered, with what that answer set", async () => {
        const { session, form } = open({ components: meetup, live });
        session.updateState('venue');
        session.updateState('capacity');
        session.updateState('notes');
        expect(asked).toHaveLength(1);
        await asked[0].answer({ state: { capacity: 120 } });
        expect(asked).toHaveLength(2);
        expect(asked[1].config.data).toMatchObject({ field: 'capacity', state: { capacity: 120 } });
        await asked[1].refuse(500, 'Failed');
        expect(asked[2].config.data).toMatchObject({ field: 'notes' });
        await asked[2].answer({ state: { notes: 'Bring a badge' } });
        expect(form().values).toMatchObject({ capacity: 120, notes: 'Bring a badge' });
    });

    it('waits for a write before it sends a change', () => {
        const { session } = open({ components: meetup, live });
        inFlight.writing = true;
        session.updateState('venue');
        expect(asked).toHaveLength(0);
        inFlight.writing = false;
        for (const listener of inFlight.listeners) listener();
        expect(asked).toHaveLength(1);
    });

    it('puts an answer to a request sent before the items moved on the items it names', async () => {
        const speakers = {
            component: 'Repeater',
            name: 'speakers',
            label: 'Speakers',
            required: false,
            minItems: 2,
            children: [text('name', { live: {} }), text('bio')],
        } as Component;
        const { session, form } = open({ components: [speakers], live });
        session.updateState('speakers.0.name');
        session.moveItems('speakers', [1, 0], () => {});
        await asked[0].answer({ fields: { 'speakers.0.bio': { hidden: true } } });
        expect(form().patches).toEqual({ 'speakers.1.bio': { hidden: true } });
    });

    describe('whose hook adds and removes items', () => {
        const speakers = {
            component: 'Repeater',
            name: 'speakers',
            label: 'Speakers',
            required: false,
            children: [
                text('name', { live: {} }),
                text('role', { default: 'Speaker' }),
                { component: 'Repeater', name: 'links', label: 'Links', required: false, children: [text('url')] },
            ],
        } as unknown as Component;
        const record = {
            speakers: [
                { name: 'Ada', role: 'Host', links: [{ url: '/ada' }, { url: '/a' }] },
                { name: '', role: '', links: [] },
                { name: 'Grace', role: 'Host', links: [] },
            ],
        };
        const show = () => {
            const opened = open({ components: [speakers, text('notes')], record, operation: 'edit', live });
            const keys = () => itemKeys(opened.form(), 'speakers');
            return { ...opened, keys };
        };

        it('puts them where the answer says, and sets and patches them by their places after the change', async () => {
            const { session, form, keys } = show();
            const before = keys();
            session.setErrors({ 'speakers.2.role': 'Taken' });
            session.updateState('speakers.0.name');
            await asked[0].answer({
                items: { speakers: [0, 2, null], 'speakers.0.links': [1, null] },
                state: { 'speakers.2.name': 'Linus', 'speakers.0.links.1.url': '/new' },
                fields: { 'speakers.1.role': { disabled: true } },
            });
            expect(form().values.speakers).toEqual([
                { name: 'Ada', role: 'Host', links: [{ url: '/a' }, { url: '/new' }] },
                { name: 'Grace', role: 'Host', links: [] },
                { name: 'Linus', role: 'Speaker', links: [] },
            ]);
            expect(form().patches).toEqual({ 'speakers.1.role': { disabled: true } });
            expect(form().errors).toEqual({ 'speakers.1.role': 'Taken' });
            expect(keys().slice(0, 2)).toEqual([before[0], before[2]]);
            expect(new Set([...before, ...keys()]).size).toBe(4);
            const said = vi.mocked(announce).mock.lastCall![0];
            expect(said.split('. ')).toEqual([
                'forms.fields.repeater.items_added',
                'forms.fields.repeater.items_removed',
                'forms.fields.repeater.items_added',
                'forms.fields.repeater.items_removed',
            ]);
        });

        it("moves another field's waiting change with its item, and drops one of an item that goes", async () => {
            vi.useFakeTimers();
            for (const [item, field] of [
                [2, 'speakers.1.name'],
                [1, undefined],
            ] as const) {
                asked = [];
                const { session } = show();
                session.updateState('speakers.0.name');
                session.updateState(`speakers.${item}.name`, 500);
                await asked[0].answer({ items: { speakers: [0, 2] } });
                vi.advanceTimersByTime(500);
                expect(asked[1]?.config.data).toEqual(field && expect.objectContaining({ field }));
            }
        });

        it('moves an upload under way with its item, and stops that of an item that goes', async () => {
            const { session, form } = show();
            const [blank, grace] = [new AbortController(), new AbortController()];
            session.item('speakers', 1).holdUpload('role', { name: 'b.png', controller: blank });
            const upload = session.item('speakers', 2).holdUpload('role', { name: 'g.png', controller: grace });
            session.updateState('speakers.0.name');
            await asked[0].answer({ items: { speakers: [0, 2, null] } });
            expect(Object.keys(form().uploads)).toEqual(['speakers.1.role']);
            expect([blank.signal.aborted, grace.signal.aborted]).toEqual([true, false]);
            upload.finish(() => 'stored/g.png');
            expect(form().values.speakers).toMatchObject([{ name: 'Ada' }, { role: 'stored/g.png' }, { name: '' }]);
        });

        it('leaves the list alone that the user edited since, with all that the answer says of its items', async () => {
            const { session, form } = show();
            session.updateState('speakers.0.name');
            session.item('speakers', 2).setValue('name', 'Grace H');
            const mine = form().values.speakers;
            await asked[0].answer({
                items: { speakers: [2, null] },
                state: { 'speakers.0.role': 'Guest', notes: 'Checked' },
                fields: { 'speakers.0.role': { disabled: true } },
            });
            expect(form().values).toEqual({ speakers: mine, notes: 'Checked' });
            expect(form().patches).toEqual({});
        });
    });

    it('asks the hook of a list that waits for a field of an item once the user leaves it, or changes the items', async () => {
        const list = {
            component: 'Repeater',
            name: 'speakers',
            label: 'Speakers',
            required: false,
            live: { onBlur: true },
            children: [text('name')],
        } as unknown as Component;
        const { session } = open({ components: [list], record: { speakers: [{ name: 'Ada' }] }, live });
        const ada = session.item('speakers', 0);
        changeField(ada, text('name') as never, 'Ada L');
        expect(asked).toHaveLength(0);
        leaveField(ada, text('name') as never, 'create');
        await asked[0].answer({});
        listEdits(session, () => list as never).insert(1, { name: '' });
        expect(asked.map(({ config }) => (config.data as { field: string }).field)).toEqual(['speakers', 'speakers']);
    });

    it('tells of an edit of a list once its items and their keys are both there', () => {
        const list = {
            component: 'Repeater',
            name: 'speakers',
            label: 'Speakers',
            required: false,
            children: [text('name')],
        } as unknown as Component;
        const { session, form } = open({ components: [list], record: { speakers: [{ name: 'Ada' }, { name: '' }] } });
        const heard: unknown[] = [];
        stops.push(session.subscribe(() => heard.push([itemKeys(form(), 'speakers'), form().values.speakers])));
        const edits = listEdits(session, () => list as never);
        const [ada, blank] = itemKeys(form(), 'speakers');
        const added = edits.insert(1, { name: 'Grace' });
        expect(edits.remove(2)).toEqual({ name: '' });
        edits.reorder([added, ada]);
        expect(heard).toEqual([
            [
                [ada, added, blank],
                [{ name: 'Ada' }, { name: 'Grace' }, { name: '' }],
            ],
            [
                [ada, added],
                [{ name: 'Ada' }, { name: 'Grace' }],
            ],
            [
                [added, ada],
                [{ name: 'Grace' }, { name: 'Ada' }],
            ],
        ]);
    });
});

describe("a session's save", () => {
    it('sends a waiting live change first, and saves once it is answered', async () => {
        const { session } = open({ components: meetup, live });
        session.setValue('venue', 'Toong');
        session.updateState('venue', Infinity);
        session.submit('post', '/admin/meetups');
        expect(asked).toHaveLength(1);
        expect(visits).toHaveLength(0);
        await asked[0].answer({ state: { capacity: 120 } });
        expect(visits).toHaveLength(1);
        expect(visits[0].data).toMatchObject({ venue: 'Toong', capacity: 120 });
    });

    it('waits for the answer that a failed live change owes it', async () => {
        const { session, form } = open({ components: meetup, live });
        session.setValue('venue', 'Toong');
        session.updateState('venue');
        session.submit('post', '/admin/meetups');
        await asked[0].refuse(500, 'Failed');
        expect(visits).toHaveLength(0);
        expect(asked).toHaveLength(1);
        expect(form().failure).toBe('refused');
        session.retry();
        expect(asked).toHaveLength(2);
        expect(asked[1].config.data).toMatchObject({ field: 'venue', state: { venue: 'Toong' } });
        expect(visits).toHaveLength(0);
        await asked[1].answer({ state: { capacity: 120 } });
        expect(visits).toHaveLength(1);
        expect(visits[0].data).toMatchObject({ venue: 'Toong', capacity: 120 });
        expect(form().failure).toBeNull();
    });

    it('asks again for a live change that failed before it', async () => {
        const { session, form } = open({ components: meetup, live });
        session.setValue('venue', 'Toong');
        session.updateState('venue');
        await asked[0].refuse(500, 'Failed');
        expect(form().failure).toBeNull();
        expect(asked).toHaveLength(1);
        session.submit('post', '/admin/meetups');
        expect(asked).toHaveLength(2);
        await asked[1].answer({ state: { capacity: 120 } });
        expect(visits[0].data).toMatchObject({ capacity: 120 });
    });

    it('goes by itself after a live change that failed offline, once both can go', async () => {
        vi.stubGlobal('navigator', { onLine: false });
        const { session, form } = open({ components: meetup, live });
        session.setValue('venue', 'Toong');
        session.updateState('venue');
        session.submit('post', '/admin/meetups');
        await asked[0].drop();
        expect(form().failure).toBe('offline');
        // The failure ends as the save waits, so that the next one is told, and heard, as another.
        session.resume();
        expect(form().failure).toBeNull();
        await asked[1].drop();
        expect(form().failure).toBe('offline');
        session.resume();
        await asked[2].answer({ state: { capacity: 120 } });
        expect(visits[0].data).toMatchObject({ capacity: 120 });
    });

    it('asks for a failed live change once, though the field changed again', async () => {
        const { session } = open({ components: meetup, live });
        session.setValue('venue', 'Toong');
        session.updateState('venue');
        await asked[0].refuse(500, 'Failed');
        session.setValue('venue', 'Dreamplex');
        session.updateState('venue');
        await asked[1].answer({ state: { capacity: 80 } });
        session.submit('post', '/admin/meetups');
        expect(asked).toHaveLength(2);
        expect(visits[0].data).toMatchObject({ venue: 'Dreamplex', capacity: 80 });
    });

    it('waits for a visit in flight', () => {
        const { session } = open({ components: meetup });
        inFlight.visiting = true;
        session.submit('post', '/admin/meetups');
        expect(visits).toHaveLength(0);
        inFlight.visiting = false;
        for (const listener of inFlight.listeners) listener();
        expect(visits).toHaveLength(1);
    });

    it('waits for its uploads', () => {
        const { session, form } = open({ components: meetup });
        const end = session.trackUpload();
        expect(form().uploading).toBe(true);
        session.submit('post', '/admin/meetups');
        expect(visits).toHaveLength(0);
        end();
        expect(form().uploading).toBe(false);
    });

    const post = [text('title'), text('excerpt')];
    const record = { title: 'Hello', excerpt: 'Short', $version: '"v1"' };

    it('merges a save that overtook it and saves again under its version', async () => {
        const { session } = open({
            components: post,
            operation: 'edit',
            record,
            endpoint: { method: 'patch', url: '/p/1' },
        });
        session.setValue('title', 'Mine');
        session.submit('patch', '/admin/posts/1');
        expect(visits[0].data).toEqual({ title: 'Mine', excerpt: 'Short' });
        expect(ifMatchOf(visits[0])).toBe('"v1"');
        await land(
            visits[0],
            page({}, { conflict: { theirs: { title: 'Hello', excerpt: 'Theirs' }, version: '"v2"' } }),
        );
        expect(visits).toHaveLength(2);
        expect(visits[1].data).toEqual({ title: 'Mine', excerpt: 'Theirs' });
        expect(ifMatchOf(visits[1])).toBe('"v2"');
    });

    it('saves a field named version like any other, beside the version of the record', async () => {
        const { session, form } = open({
            components: [text('version')],
            operation: 'edit',
            record: { version: '1.0', $version: '"v1"' },
            endpoint: { method: 'patch', url: '/releases/1' },
        });
        session.setValue('version', '2.0');
        session.submit('patch', '/releases/1');
        expect(visits[0].data).toEqual({ version: '2.0' });
        expect(ifMatchOf(visits[0])).toBe('"v1"');
        await land(visits[0], page({}, { conflict: { theirs: { version: '1.5' }, version: '"v2"' } }));
        expect(form().conflicts.map(({ mine, theirs }) => [mine, theirs])).toEqual([['2.0', '1.5']]);
        session.resolveConflicts([]);
        expect(visits[1].data).toEqual({ version: '2.0' });
        expect(ifMatchOf(visits[1])).toBe('"v2"');
    });

    it("names no version for a field named version that an action's modal fills", () => {
        const { session } = open({ components: [text('version')], record: { version: '1.0' } });
        session.setValue('version', '2.0');
        session.submit('post', '/releases/1/actions/tag');
        expect(visits[0].data).toEqual({ version: '2.0' });
        expect(ifMatchOf(visits[0])).toBeUndefined();
    });

    it('lists the fields that both changed, and saves nothing until the user chooses', async () => {
        const { session, form } = open({
            components: post,
            operation: 'edit',
            record,
            endpoint: { method: 'patch', url: '/p/1' },
        });
        session.setValue('title', 'Mine');
        session.submit('patch', '/admin/posts/1');
        await land(
            visits[0],
            page({}, { conflict: { theirs: { title: 'Theirs', excerpt: 'Short' }, version: '"v2"' } }),
        );
        expect(form().conflicts.map(({ field, mine, theirs }) => [field.name, mine, theirs])).toEqual([
            ['title', 'Mine', 'Theirs'],
        ]);
        expect(visits).toHaveLength(1);
        session.resolveConflicts(['title']);
        expect(visits[1].data).toEqual({ title: 'Theirs', excerpt: 'Short' });
        expect(ifMatchOf(visits[1])).toBe('"v2"');
    });

    it("keeps the user's values when the save failed", async () => {
        const { session, form } = open({ components: post, operation: 'edit', record });
        session.setValue('title', 'Mine');
        session.submit('patch', '/admin/posts/1');
        await land(visits[0], page({}, { toasts: [{ status: 'danger', title: 'Session expired' }] }));
        expect(form().values.title).toBe('Mine');
        expect(form().isDirty).toBe(true);
    });

    it('shows the errors of a save that the server refused', () => {
        const { session, form } = open({ components: post });
        session.submit('post', '/admin/posts');
        visits[0].options.onError?.({ title: 'Required' });
        expect(form().errors).toEqual({ title: 'Required' });
    });

    it.each([
        ['offline', false],
        ['unreachable', true],
    ])('keeps a save that the network dropped as %s, and sends it again with the latest values', (failure, onLine) => {
        vi.stubGlobal('navigator', { onLine });
        const { session, form } = open({ components: post });
        session.setValue('title', 'Hello');
        session.submit('post', '/admin/posts?_another=1');
        drop(visits[0]);
        expect(form().failure).toBe(failure);
        session.setValue('title', 'Hello, world');
        session.retry();
        expect(visits[1]).toMatchObject({ url: '/admin/posts?_another=1', data: { title: 'Hello, world' } });
        expect(form().failure).toBeNull();
    });

    it('leaves a create whose answer was lost to the user, even once the browser is back online', () => {
        const network = { onLine: true };
        vi.stubGlobal('navigator', network);
        const { session, form } = open({ components: post });
        session.setValue('title', 'Hello');
        session.submit('post', '/admin/posts');
        network.onLine = false;
        drop(visits[0]);
        expect(form().failure).toBe('unreachable');
        network.onLine = true;
        session.resume();
        expect(visits).toHaveLength(1);
        session.retry();
        expect(visits).toHaveLength(2);
    });

    it('sends a create that never left again, once the browser is back online', () => {
        vi.stubGlobal('navigator', { onLine: false });
        const { session } = open({ components: post });
        session.submit('post', '/admin/posts');
        drop(visits[0]);
        session.resume();
        expect(visits).toHaveLength(2);
    });

    it.each([
        ['an edit whose version the server checks', record, 2],
        ['no edit of a resource that checks none', { title: 'Hello', excerpt: 'Short' }, 1],
    ])('sends again by itself, once its answer was lost, %s', (_, edited, sent) => {
        const { session } = open({
            components: post,
            operation: 'edit',
            record: edited,
            endpoint: { method: 'patch', url: '/p/1' },
        });
        session.setValue('title', 'Mine');
        session.submit('patch', '/admin/posts/1');
        drop(visits[0]);
        session.resume();
        expect(visits).toHaveLength(sent);
    });

    it('leaves a save that the server refused to the user', () => {
        const { session } = open({ components: post, operation: 'edit', record });
        session.submit('patch', '/admin/posts/1');
        visits[0].options.onHttpException?.({ status: 500 } as never);
        visits[0].options.onFinish?.({} as never);
        session.resume();
        expect(visits).toHaveLength(1);
    });

    it('says that the server refused a save, and nothing of one that landed', async () => {
        const { session, form } = open({ components: post });
        session.submit('post', '/admin/posts');
        await land(visits[0], page({}, { toasts: [{ status: 'danger', title: 'Not yours' }] }));
        expect(form().failure).toBe('refused');
        session.retry();
        await land(visits[1], page({}));
        expect(form().failure).toBeNull();
        session.retry();
        expect(visits).toHaveLength(2);
    });

    it('starts over from the record as saved, and keeps what the user typed while the autosave ran', async () => {
        vi.useFakeTimers();
        const { session, form } = open({
            components: post,
            operation: 'edit',
            record,
            endpoint: { method: 'patch', url: '/p/1' },
            autosave: { delay: 1000 },
        });
        session.setValue('title', 'Hello, world');
        vi.advanceTimersByTime(1000);
        expect(visits[0].url).toBe('/p/1?_autosave=1');
        session.setValue('excerpt', 'Short, and more');
        await land(visits[0], page({ record: { title: 'Hello, world', excerpt: 'Short', $version: '"v2"' } }));
        expect(form().autosave).toBe('saved');
        expect(form().values).toEqual({ title: 'Hello, world', excerpt: 'Short, and more' });
        expect(form().isDirty).toBe(true);
        session.submit('patch', '/admin/posts/1');
        expect(ifMatchOf(visits[1])).toBe('"v2"');
    });

    it('starts over from the record as saved, and keeps what the user typed while the save ran', async () => {
        const { session, form } = open({ components: post, operation: 'edit', record });
        session.setValue('title', 'Hello, world');
        session.submit('patch', '/admin/posts/1');
        session.setValue('excerpt', 'Short, and more');
        await land(visits[0], page({ record: { title: 'Hello, World', excerpt: 'Short', $version: '"v2"' } }));
        expect(form().values).toEqual({ title: 'Hello, World', excerpt: 'Short, and more' });
        expect(form().isDirty).toBe(true);
        session.submit('patch', '/admin/posts/1');
        expect(visits[1].data).toEqual({ title: 'Hello, World', excerpt: 'Short, and more' });
        expect(ifMatchOf(visits[1])).toBe('"v2"');
    });

    it("saves nothing again on its own that the user's save was refused, until the next change", async () => {
        vi.useFakeTimers();
        const { session } = open({
            components: post,
            operation: 'edit',
            record,
            endpoint: { method: 'patch', url: '/p/1' },
            autosave: { delay: 1000 },
        });
        session.setValue('title', '');
        session.submit('patch', '/admin/posts/1');
        visits[0].options.onStart?.({} as never);
        visits[0].options.onError?.({ title: 'Required.' });
        visits[0].options.onFinish?.({} as never);
        vi.advanceTimersByTime(2000);
        expect(visits).toHaveLength(1);
        session.setValue('title', 'Hello, world');
        vi.advanceTimersByTime(1000);
        expect(visits.map(({ url }) => url)).toEqual(['/admin/posts/1', '/p/1?_autosave=1']);
    });

    it('counts what the user typed while the save of a form without a record ran as changed', async () => {
        const { session, form } = open({ components: post });
        session.setValue('title', 'Hello');
        session.submit('patch', '/admin/settings');
        session.setValue('title', 'Hello, world');
        await land(visits[0], page({}));
        expect(form().values.title).toBe('Hello, world');
        expect(form().isDirty).toBe(true);
        session.setValue('title', 'Hello');
        expect(form().isDirty).toBe(false);
    });

    it("saves a section's fields alone and keeps the user's changes to the others", async () => {
        const fields = [text('name'), text('password', { type: 'password' })];
        const { session, form } = open({
            components: fields,
            operation: 'edit',
            record: { name: 'Tess', $version: '"v1"' },
            endpoint: { method: 'patch', url: '/staff/1' },
        });
        session.setValue('name', 'Tessa');
        session.setValue('password', 'correct horse');
        session.saveAlone(['password']);
        expect(visits[0]).toMatchObject({
            url: '/staff/1?_section=1',
            data: { password: 'correct horse' },
        });
        expect(ifMatchOf(visits[0])).toBe('"v1"');
        await land(visits[0], page({ record: { name: 'Tess', $version: '"v2"' } }));
        expect(form().values).toEqual({ name: 'Tessa', password: '' });
    });

    it('keeps what the user typed while a section saved when the save conflicts, and saves the section again', async () => {
        const { session } = open({
            components: post,
            operation: 'edit',
            record,
            endpoint: { method: 'patch', url: '/p/1' },
        });
        session.setValue('title', 'Mine');
        session.saveAlone(['title']);
        session.setValue('title', 'Mine, and more');
        session.setValue('excerpt', 'Typed meanwhile');
        await land(
            visits[0],
            page({}, { conflict: { theirs: { title: 'Hello', excerpt: 'Short' }, version: '"v2"' } }),
        );
        expect(session.getSnapshot().values).toEqual({ title: 'Mine, and more', excerpt: 'Typed meanwhile' });
        expect(visits[1].data).toEqual({ title: 'Mine, and more' });
        expect(ifMatchOf(visits[1])).toBe('"v2"');
    });

    describe('with items that the user changes while it runs', () => {
        const chapters = {
            component: 'Repeater',
            name: 'chapters',
            label: 'Chapters',
            required: false,
            children: [text('title'), { component: 'FileUpload', name: 'cover', label: 'Cover', required: false }],
        } as unknown as Component;
        const one = { id: 1, title: 'One', cover: null };
        const added = { title: 'Two', cover: 'token' };
        const saved = { chapters: [one, { id: 2, title: 'Two', cover: 'covers/two.jpg' }], $version: '"v2"' };

        // The autosave of a chapter that the user added goes, `edit` runs, and the save lands.
        async function during(edit: (session: ReturnType<typeof open>['session']) => void) {
            vi.useFakeTimers();
            const { session, form } = open({
                components: [chapters],
                operation: 'edit',
                record: { chapters: [one], $version: '"v1"' },
                endpoint: { method: 'patch', url: '/p/1' },
                autosave: { delay: 1000 },
            });
            session.moveItems('chapters', [0, -1], () => session.setValue('chapters', [one, added]));
            vi.advanceTimersByTime(1000);
            expect(visits[0].data.chapters).toEqual([one, added]);
            edit(session);
            await land(visits[0], page({ record: saved }));
            return form().values.chapters;
        }

        it('gives an edited item its saved key and file', async () => {
            const kept = await during((session) => session.setValue('chapters', [one, { ...added, title: 'Second' }]));
            expect(kept).toEqual([one, { id: 2, title: 'Second', cover: 'covers/two.jpg' }]);
        });

        it('follows a moved item', async () => {
            const kept = await during((session) => {
                session.moveItems('chapters', [1, 0], () => session.setValue('chapters', [added, one]));
            });
            expect(kept).toEqual([saved.chapters[1], one]);
        });

        it('gives an item added before another no key', async () => {
            const kept = await during((session) => {
                session.moveItems('chapters', [-1, 0, 1], () =>
                    session.setValue('chapters', [{ title: 'Preface', cover: null }, one, added]),
                );
            });
            expect(kept).toEqual([{ title: 'Preface', cover: null }, one, saved.chapters[1]]);
        });

        it('leaves out a deleted item', async () => {
            const kept = await during((session) => {
                session.moveItems('chapters', [1], () => session.setValue('chapters', [added]));
            });
            expect(kept).toEqual([saved.chapters[1]]);
        });
    });

    it("replaces an upload's token in a text that the user goes on typing", async () => {
        vi.useFakeTimers();
        const body = { component: 'MarkdownEditor', name: 'body', label: 'Body', required: false } as Component;
        const { session, form } = open({
            components: [body],
            operation: 'edit',
            record: { body: '', $version: '"v1"' },
            endpoint: { method: 'patch', url: '/p/1' },
            autosave: { delay: 1000 },
        });
        session.setValue('body', 'See ![a](token)');
        vi.advanceTimersByTime(1000);
        session.setValue('body', 'See ![a](token) and');
        await land(visits[0], page({ record: { body: 'See ![a](/storage/a.jpg)', $version: '"v2"' } }));
        expect(form().values.body).toBe('See ![a](/storage/a.jpg) and');
    });
});

describe("a session's save buttons", () => {
    const publish: SaveButton = { name: 'publish', label: 'Publish', values: { status: 'live' } };
    const components = [
        text('title'),
        text('status', { default: 'draft' }),
        text('slug', { disabledWhen: { op: 'eq', field: 'status', value: 'live' } }),
        text('excerpt', { visibleWhen: { op: 'eq', field: 'status', value: 'live' } }),
    ];
    const endpoint = { method: 'patch' as const, url: '/admin/posts/1?tab=mine' };
    const record = { title: 'Rust', status: 'draft', slug: 'rust', excerpt: null, $version: '"v3"' };
    const names = (form: { saveButtons: SaveButton[] }) => form.saveButtons.map(({ name }) => name);

    it("sends the form's own values and those of the fields that the button opens", () => {
        const { session } = open({ operation: 'edit', record, components, endpoint, saveButtons: [publish] });

        session.setValue('slug', 'rust-1');
        session.saveWith(publish);
        expect(visits[0]).toMatchObject({
            method: 'patch',
            url: '/admin/posts/1?tab=mine&_button=publish',
            data: { title: 'Rust', status: 'draft', slug: 'rust-1', excerpt: '' },
        });
        expect(ifMatchOf(visits[0])).toBe('"v3"');
    });

    it('shows what a refused save asks for, and keeps the values, until another answer', async () => {
        const { session, form } = open({ operation: 'edit', record, components, endpoint, saveButtons: [publish] });

        expect(form().states.get('excerpt')?.hidden).toBe(true);
        session.saveWith(publish);
        visits[0].options.onError?.({ excerpt: 'Required' }, {} as never);
        visits[0].options.onFinish?.({} as never);
        expect(form().states.get('excerpt')?.hidden).toBe(false);
        expect(form().states.get('slug')?.disabled).toBe(false);
        expect(form().values.status).toBe('draft');
        expect(names(form())).toEqual(['publish']);

        session.setValue('excerpt', 'Fast');
        session.submit('patch', endpoint.url);
        expect(visits[1].data).toEqual({ title: 'Rust', status: 'draft', slug: 'rust' });
        expect(ifMatchOf(visits[1])).toBe('"v3"');
        await visits[1].options.onSuccess?.(page({ record }), {} as never);
        expect(form().states.get('excerpt')?.hidden).toBe(true);
    });

    it('goes again with the button after a save that overtook it, or that failed', async () => {
        const { session } = open({ operation: 'edit', record, components, endpoint, saveButtons: [publish] });

        session.saveWith(publish);
        const conflict = { version: '"v4"', theirs: { title: 'Rust 2', status: 'draft', slug: 'rust', excerpt: null } };
        await visits[0].options.onSuccess?.(page({}, { conflict }), {} as never);
        visits[0].options.onFinish?.({} as never);
        expect(visits[1].url).toBe('/admin/posts/1?tab=mine&_button=publish');
        expect(ifMatchOf(visits[1])).toBe('"v4"');

        visits[1].options.onNetworkError?.(new Error('Offline') as never);
        visits[1].options.onFinish?.({} as never);
        session.retry();
        expect(visits[2].url).toBe('/admin/posts/1?tab=mine&_button=publish');
    });

    it('are those that would change the form, and whose fields the user may write', () => {
        const saveButtons: SaveButton[] = [
            publish,
            { name: 'on-create', label: 'On create', values: { status: 'live' }, hiddenOn: ['edit'] },
            { name: 'missing', label: 'Missing', values: { status: 'live', reviewer: 1 } },
            { name: 'locked', label: 'Locked', values: { author: 'Ada' } },
            { name: 'closing', label: 'Closing', values: { status: 'live', slug: 'x' } },
            {
                name: 'untitled',
                label: 'Untitled',
                values: { status: 'live' },
                hiddenWhen: { op: 'filled', field: 'title' },
            },
        ];
        const all = [...components, text('author', { disabledOn: ['edit'] })];
        const { session, form } = open({ operation: 'edit', record, components: all, endpoint, saveButtons });

        expect(names(form())).toEqual(['publish']);
        session.setValue('title', '');
        expect(names(form())).toEqual(['publish', 'untitled']);
        session.setValue('status', 'live');
        expect(names(form())).toEqual([]);
    });
});

describe("a session's record that another user saved", () => {
    const post = [text('title'), text('excerpt')];

    it('merges their save and takes their version once the user chooses', () => {
        const { session, form } = open({
            components: post,
            operation: 'edit',
            record: { title: 'Hello', excerpt: 'Short', $version: '"v1"' },
            endpoint: { method: 'patch', url: '/admin/posts/1' },
        });
        session.setValue('title', 'Mine');
        const snapshot = form().values;
        session.mergeRecord({ title: 'Theirs', excerpt: 'New', $version: '"v3"' }, snapshot);
        expect(form().values).toEqual({ title: 'Mine', excerpt: 'New' });
        expect(form().recordConflicts.map(({ field }) => field.name)).toEqual(['title']);
        session.resolveRecordConflicts(['title']);
        expect(form().values.title).toBe('Theirs');
        expect(form().recordConflicts).toEqual([]);
        session.submit('patch', '/admin/posts/1');
        expect(ifMatchOf(visits[0])).toBe('"v3"');
    });
});

describe("a session's suggestions", () => {
    const post = [
        text('title'),
        text('excerpt'),
        text('fee', { hiddenWhen: { op: 'filled', field: 'title' } }),
        { component: 'Repeater', name: 'chapters', label: 'Chapters', required: false, children: [text('title')] },
    ] as Component[];
    const record = {
        title: 'Hello',
        excerpt: 'Short',
        fee: '10',
        chapters: [{ title: 'One' }, { title: 'Two' }],
        $version: '"v1"',
    };
    const edit = {
        components: post,
        operation: 'edit',
        record,
        endpoint: { method: 'patch', url: '/admin/posts/1' },
    } as const;

    it('shows a value beside its field, and writes it as the user would once accepted', () => {
        const { session, form } = open(edit);
        session.suggest([{ field: 'title', label: 'Title', value: 'Rust in production' }]);
        expect(session.getField('title').suggestion).toEqual({ value: 'Rust in production', label: 'Title' });
        expect(form().values.title).toBe('Hello');
        session.acceptSuggestion('title');
        expect(form().values.title).toBe('Rust in production');
        expect(form().suggestions).toEqual({});
        expect(form().isDirty).toBe(true);
    });

    it('keeps a field that the user edited after the suggestion, and takes the others with Accept all', () => {
        const { session, form } = open(edit);
        session.suggest([
            { field: 'title', label: 'Title', value: 'Rust in production' },
            { field: 'excerpt', label: 'Excerpt', value: 'A year of it' },
        ]);
        session.setValue('title', 'Mine');
        session.acceptSuggestions();
        expect(form().values).toMatchObject({ title: 'Mine', excerpt: 'A year of it' });
        expect(form().suggestions).toEqual({});
    });

    it("gives an item's field its suggestion, which the item's store accepts", () => {
        const { session, form } = open(edit);
        session.suggest([{ field: 'chapters.1.title', label: 'Chapters', value: 'Second' }]);
        const chapter = session.item('chapters', 1);
        expect(chapter.getField('title').suggestion).toMatchObject({ value: 'Second' });
        expect(session.item('chapters', 0).getField('title').suggestion).toBeUndefined();
        chapter.acceptSuggestion('title');
        expect(form().values.chapters).toEqual([{ title: 'One' }, { title: 'Second' }]);
    });

    it("takes no suggestion for a field that it hides, or that the form doesn't show", () => {
        const { session, form } = open(edit);
        session.suggest([
            { field: 'fee', label: 'Fee', value: '0' },
            { field: 'secret', label: 'Secret', value: 'x' },
        ]);
        expect(form().suggestions).toEqual({});
    });

    it("saves an accepted value at the record's version, as the user's own edit", () => {
        const { session } = open(edit);
        session.suggest([{ field: 'excerpt', label: 'Excerpt', value: 'A year of it' }]);
        session.acceptSuggestion('excerpt');
        session.submit('patch', '/admin/posts/1');
        expect(visits[0].data).toMatchObject({ excerpt: 'A year of it' });
        expect(ifMatchOf(visits[0])).toBe('"v1"');
    });

    it('dismisses a suggestion, and every one at once', () => {
        const { session, form } = open(edit);
        session.suggest([
            { field: 'title', label: 'Title', value: 'Rust in production' },
            { field: 'excerpt', label: 'Excerpt', value: 'A year of it' },
        ]);
        session.dismissSuggestion('title');
        expect(Object.keys(form().suggestions)).toEqual(['excerpt']);
        session.dismissSuggestions();
        expect(form().suggestions).toEqual({});
        expect(form().values).toMatchObject({ title: 'Hello', excerpt: 'Short' });
    });
});

describe("a session's validation", () => {
    const capacity = [text('venue'), text('capacity', { type: 'number' })];

    it('validates the values the save would send, and takes what a step changed', () => {
        const { session, form } = open({
            components: capacity,
            endpoint: { method: 'post', url: '/admin/meetups' },
        });
        const onValid = vi.fn();
        session.setValue('venue', 'Toong');
        session.validate(['venue'], onValid);
        const [callback] = vi.mocked(createValidator).mock.lastCall ?? [];
        const client = { post: vi.fn(() => Promise.resolve()) };
        void callback?.(client as never);
        expect(client.post).toHaveBeenCalledWith('/admin/meetups', { venue: 'Toong', capacity: null });
        const config = precognition.created[0].validate.mock.calls[0][0] as ValidationConfig;
        expect(config.only).toEqual(['venue']);
        const header = encodeURIComponent(JSON.stringify({ state: { capacity: 120 } }));
        config.onPrecognitionSuccess?.({
            status: 204,
            data: '',
            headers: { 'halogen-form-state': header },
        });
        expect(form().values.capacity).toBe(120);
        expect(onValid).toHaveBeenCalledOnce();
    });

    it('validates a field as the user leaves it, unless an action wraps its input', () => {
        const { session } = open({
            components: capacity,
            endpoint: { method: 'post', url: '/admin/meetups' },
        });
        session.setValue('venue', 'Toong');
        session.validateField('venue');
        expect(precognition.created[0].validate).toHaveBeenCalledWith('venue', 'Toong', expect.any(Object));
        const wrapped = open({
            components: capacity,
            endpoint: { method: 'post', url: '/x', wrap: (input) => ({ input }) },
        });
        wrapped.session.validateField('venue');
        expect(precognition.created).toHaveLength(1);
    });

    it('validates a translatable field in the locale that the user types in alone', () => {
        const { session } = open({
            components: [{ component: 'TextInput', name: 'title', label: 'Title', translatable: true }] as Component[],
            endpoint: { method: 'post', url: '/admin/meetups' },
            locales: {
                available: [
                    { code: 'en', label: 'English' },
                    { code: 'vi', label: 'Vietnamese' },
                ],
                active: 'en',
            },
        });
        session.setLocale('vi');
        session.setValue('title', 'Gặp mặt');
        session.validateField('title');
        expect(precognition.created[0].validate).toHaveBeenCalledWith('title.vi', 'Gặp mặt', expect.any(Object));
    });

    it('finds every step valid in a form that saves nowhere', () => {
        const { session } = open({ components: capacity });
        const onValid = vi.fn();
        session.validate(['venue'], onValid);
        session.validateField('venue');
        expect(onValid).toHaveBeenCalledOnce();
        expect(precognition.created).toHaveLength(0);
    });
});

describe("a session's refused requests", () => {
    it("show the refusal's message, but for a 401, which tells that the login has ended", async () => {
        const { session, form } = open({
            components: meetup,
            live,
            endpoint: { method: 'post', url: '/admin/meetups' },
            actions: { url: '/admin/meetups/form-actions', action: 'create', states: { publish: {} } },
        });
        session.setValue('venue', 'Toong');
        session.updateState('venue');
        await asked[0].refuse(401, 'Unauthenticated.');
        expect(endSession).toHaveBeenCalledTimes(1);
        session.runAction({ name: 'publish' } as FormAction);
        await asked[1].refuse(401, 'Unauthenticated.');
        expect(endSession).toHaveBeenCalledTimes(2);
        expect(form().runningAction).toBeNull();
        session.validate(['venue'], vi.fn());
        const config = precognition.created[0].validate.mock.calls[0][0] as ValidationConfig;
        config.onUnauthorized?.({ status: 401, data: { message: 'Unauthenticated.' }, headers: {} }, {} as never);
        expect(endSession).toHaveBeenCalledTimes(3);
        expect(notify).not.toHaveBeenCalled();
        expect(form().values.venue).toBe('Toong');

        session.runAction({ name: 'publish' } as FormAction);
        await asked[2].refuse(403, 'Only editors publish.');
        expect(notify).toHaveBeenCalledExactlyOnceWith({ status: 'danger', title: 'Only editors publish.' });
        expect(endSession).toHaveBeenCalledTimes(3);
    });
});

describe("a session's actions", () => {
    const fields = [text('title'), text('slug'), text('status')];

    it('runs a transform in the browser', () => {
        const { session, form } = open({ components: fields });
        session.setValue('title', 'Hello World');
        session.runAction({
            name: 'slugify',
            transform: { type: 'set', field: 'slug', from: 'title', using: 'slug' },
        } as FormAction);
        expect(form().values.slug).toBe('hello-world');
    });

    it('runs an action on the server and takes its answer', async () => {
        const { session, form } = open({
            components: fields,
            actions: { url: '/admin/posts/form-actions', action: 'create', states: { publish: {} } },
        });
        session.runAction({ name: 'publish' } as FormAction);
        expect(form().runningAction).toBe('publish');
        expect(asked[0].config.url).toBe('/admin/posts/form-actions/publish');
        await asked[0].answer({
            state: { status: 'published' },
            notification: { status: 'success', title: 'Done' },
        });
        expect(form().values.status).toBe('published');
        expect(notify).toHaveBeenCalledWith({ status: 'success', title: 'Done' });
        expect(form().runningAction).toBeNull();
    });

    it('visits the confirm page for an action that asks who runs it, with what the action sent', async () => {
        const leaving: boolean[] = [];
        vi.mocked(router.post).mockImplementation((url, data) => {
            leaving.push(isVisitingConfirmation());
            visits.push({ method: 'post', url: String(url), data: data as Visit['data'], options: {} });
        });
        const { session, form } = open({
            components: fields,
            actions: { url: '/admin/posts/form-actions', action: 'create', states: { publish: {} } },
        });
        session.setValue('title', 'Hello');
        session.runAction({ name: 'publish' } as FormAction);
        await asked[0].refuse(423, "Confirm it's you.");
        expect(visits).toEqual([
            { method: 'post', url: '/admin/posts/form-actions/publish', data: asked[0].config.data, options: {} },
        ]);
        expect(leaving).toEqual([true]);
        expect(isVisitingConfirmation()).toBe(false);
        expect(notify).not.toHaveBeenCalled();
        expect(form().runningAction).toBeNull();
    });

    it("saves once the action's answer applied", async () => {
        const { session } = open({
            components: fields,
            actions: { url: '/admin/posts/form-actions', action: 'create', states: { publish: {} } },
        });
        session.setValue('title', 'Hello');
        session.runAction({ name: 'publish' } as FormAction);
        session.submit('post', '/admin/posts');
        expect(visits).toHaveLength(0);
        await asked[0].answer({ state: { status: 'published' } });
        expect(visits).toHaveLength(1);
        expect(visits[0].data).toEqual({ title: 'Hello', slug: '', status: 'published' });
    });

    it("runs one with its modal's input, whose errors go to the modal", async () => {
        const { session, form } = open({
            components: fields,
            actions: { url: '/admin/posts/form-actions', action: 'create', states: { quote: {} } },
        });
        const { session: modal } = open({ components: [text('hours')] });
        const onDone = vi.fn();
        const quote = { name: 'quote', schema: [text('hours')] } as FormAction;
        const { signal } = new AbortController();
        const run = () => session.runAction(quote, { form: modal, signal, onDone });

        run();
        expect(asked[0].config.data).toMatchObject({ action: 'create', input: { hours: '' } });
        expect(modal.getSnapshot().processing).toBe(true);
        await asked[0].refuse(422, 'Invalid.', { hours: ['Enter the hours.'] });
        expect(modal.getSnapshot()).toMatchObject({ processing: false, errors: { hours: 'Enter the hours.' } });
        expect(notify).not.toHaveBeenCalled();

        modal.setValue('hours', '3');
        run();
        await asked[1].refuse(422, 'Name the post first.', { title: ['Name the post first.'] });
        expect(notify).toHaveBeenCalledExactlyOnceWith({ status: 'danger', title: 'Name the post first.' });
        expect(onDone).not.toHaveBeenCalled();

        run();
        expect(asked[2].config.data).toMatchObject({ input: { hours: '3' } });
        await asked[2].answer({ state: { title: '3 hours' } });
        expect(onDone).toHaveBeenCalledOnce();
        expect(form().values.title).toBe('3 hours');
        expect(modal.getSnapshot().processing).toBe(false);
    });

    it("shows an error of the page's own field beside those of the modal", async () => {
        const { session } = open({
            components: fields,
            actions: { url: '/admin/posts/form-actions', action: 'create', states: { quote: {} } },
        });
        const { session: modal } = open({ components: [text('hours')] });
        const { signal } = new AbortController();
        session.runAction({ name: 'quote' } as FormAction, { form: modal, signal, onDone: vi.fn() });
        await asked[0].refuse(422, 'Invalid.', { hours: ['Enter the hours.'], title: ['Name the post first.'] });
        expect(modal.getSnapshot().errors).toEqual({ hours: 'Enter the hours.' });
        expect(notify).toHaveBeenCalledExactlyOnceWith({ status: 'danger', title: 'Name the post first.' });
    });

    it('runs what a modal submits during a save once the save lands, unless the modal has closed', async () => {
        const { session } = open({
            components: fields,
            actions: { url: '/admin/posts/form-actions', action: 'create', states: { quote: {} } },
        });
        const { session: modal } = open({ components: [text('hours')] });
        const closing = new AbortController();
        const run = () =>
            session.runAction({ name: 'quote' } as FormAction, {
                form: modal,
                signal: closing.signal,
                onDone: vi.fn(),
            });
        const save = () => {
            session.submit('post', '/admin/posts');
            visits.at(-1)!.options.onStart?.({} as never);
        };

        save();
        run();
        expect(asked).toHaveLength(0);
        expect(modal.getSnapshot().processing).toBe(true);
        drop(visits[0]);
        expect(asked).toHaveLength(1);
        await asked[0].answer({ state: {} });

        save();
        run();
        closing.abort();
        drop(visits[1]);
        expect(asked).toHaveLength(1);
        expect(modal.getSnapshot().processing).toBe(false);
    });

    describe('that requires a confirmation', () => {
        const publish = { name: 'publish', requiresPasswordConfirmation: true } as FormAction;
        const actions = { url: '/admin/posts/form-actions', action: 'create', states: { publish: {} } } as const;
        beforeEach(() => {
            const panel = { path: '/admin', locale: 'en', passwordConfirmationUrl: '/admin/confirm-password' };
            vi.mocked(shownPanel).mockReturnValue(panel as never);
        });
        afterEach(() => void vi.mocked(shownPanel).mockReset());

        it('saves once its answer applied, though the user saved while the server was asked who runs it', async () => {
            const { session, form } = open({ components: fields, actions });
            session.setValue('title', 'Hello');
            session.runAction(publish);
            session.submit('post', '/admin/posts');
            expect(form().runningAction).toBe('publish');
            await asked[0].answer({ confirmed: true });
            expect(asked[1].config.url).toBe('/admin/posts/form-actions/publish');
            expect(visits).toHaveLength(0);
            await asked[1].answer({ state: { status: 'published' } });
            expect(visits.map(({ data }) => data)).toEqual([{ title: 'Hello', slug: '', status: 'published' }]);
        });

        it('runs nothing once the form has left the page', async () => {
            const { session } = open({ components: fields, actions });
            session.runAction(publish);
            stops.pop()?.();
            await asked[0].answer({ confirmed: true });
            expect(asked).toHaveLength(1);
        });
    });
});
