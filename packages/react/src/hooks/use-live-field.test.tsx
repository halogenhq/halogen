// @vitest-environment jsdom
import {
    mergePatches,
    resolveForm,
    type AnyComponent,
    type FormStatePatch,
    type FormStore,
    type LiveEndpoint,
} from '@halogenhq/core';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { http, router } from '@inertiajs/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { FormRenderer } from '@/components/form/form-renderer';
import { useFormStore } from '@/lib/form-store';

/** A request that the test answers when it chooses, in any order. */
type Pending = {
    body: { action: string; field: string; state: Record<string, unknown> };
    answer: (patch: FormStatePatch) => void;
};

let pending: Pending[] = [];

beforeEach(() => {
    pending = [];
    const request = vi.fn(
        ({ data }: { data: Pending['body'] }) =>
            new Promise((resolve) => {
                pending.push({ body: data, answer: (patch) => resolve({ data: JSON.stringify(patch) }) });
            }),
    );
    vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    vi.useRealTimers();
});

const live: LiveEndpoint = { url: '/admin/meetups/form-state', action: 'create' };

function components(venue: Record<string, unknown> = { live: {} }): AnyComponent[] {
    return [
        { component: 'TextInput', name: 'venue', label: 'Venue', required: false, ...venue },
        { component: 'TextInput', name: 'capacity', label: 'Capacity', required: false, type: 'number' },
        { component: 'TextInput', name: 'notes', label: 'Notes', required: false },
        {
            component: 'Select',
            name: 'room',
            label: 'Room',
            required: false,
            options: [{ value: 'hall', label: 'Hall' }],
        },
    ] as AnyComponent[];
}

/** Renders a create form whose live fields send their state, and keeps the latest store in `store.current`. */
function renderForm(schema = components()) {
    const store: { current?: FormStore } = {};
    function Form() {
        store.current = useFormStore(schema, 'create', undefined, undefined, live);
        return <FormRenderer store={store.current} resourceUrl="/admin/meetups" />;
    }
    render(<Form />);
    return store as { current: FormStore };
}

async function answer(request: Pending, patch: FormStatePatch) {
    await act(async () => request.answer(patch));
}

describe("an item's live field", () => {
    const agenda = [
        {
            component: 'Repeater',
            name: 'speakers',
            label: 'Speakers',
            required: false,
            minItems: 1,
            children: [
                { component: 'TextInput', name: 'name', label: 'Name', required: false, live: {} },
                { component: 'TextInput', name: 'role', label: 'Role', required: false },
                { component: 'TextInput', name: 'bio', label: 'Bio', required: false },
            ],
        },
    ] as AnyComponent[];

    it("sends its path in the form, and sets the item's own fields by theirs", async () => {
        const store = renderForm(agenda);
        fireEvent.change(await screen.findByLabelText('Name'), { target: { value: 'Grace' } });
        expect(pending).toHaveLength(1);
        expect(pending[0].body.field).toBe('speakers.0.name');
        await answer(pending[0], {
            state: { 'speakers.0.role': 'Grace speaks' },
            fields: { 'speakers.0.bio': { hidden: true } },
        });
        expect(store.current.values.speakers).toEqual([
            expect.objectContaining({ name: 'Grace', role: 'Grace speaks' }),
        ]);
        expect(screen.getByLabelText('Bio').closest('[hidden]')).not.toBeNull();
    });

    it('submits nothing of the fields that a patch hides or disables in an item', async () => {
        const store = renderForm(agenda);
        fireEvent.change(await screen.findByLabelText('Name'), { target: { value: 'Grace' } });
        await answer(pending[0], {
            state: { 'speakers.0.role': 'Grace speaks' },
            fields: { 'speakers.0.role': { disabled: true }, 'speakers.0.bio': { hidden: true } },
        });
        expect(store.current.submitted.speakers).toEqual([{ name: 'Grace' }]);
    });

    const lineup = [{ ...agenda[0], minItems: 2, itemLabel: 'name', cloneable: true, reorderableWithButtons: true }];
    const name = (index: number) => document.getElementById(`speakers.${index}.name`) as HTMLInputElement;

    it('keeps a patch on its item as the items move, are added and are deleted', async () => {
        const store = renderForm(lineup as AnyComponent[]);
        await screen.findAllByLabelText('Name');
        fireEvent.change(name(0), { target: { value: 'Grace' } });
        await answer(pending[0], { fields: { 'speakers.0.bio': { hidden: true } } });

        fireEvent.click(screen.getByRole('button', { name: 'Move Item 2 up' }));
        expect(name(1).value).toBe('Grace');
        expect(store.current.patches).toEqual({ 'speakers.1.bio': { hidden: true } });

        fireEvent.click(screen.getByRole('button', { name: 'Clone Item 1' }));
        expect(store.current.patches).toEqual({ 'speakers.2.bio': { hidden: true } });

        fireEvent.click(screen.getAllByRole('button', { name: 'Delete Item 1' })[0]);
        expect(name(1).value).toBe('Grace');
        expect(store.current.patches).toEqual({ 'speakers.1.bio': { hidden: true } });

        fireEvent.click(screen.getByRole('button', { name: 'Delete Grace' }));
        expect(store.current.patches).toEqual({});
    });

    it('puts the answer to a request sent before the items moved on the items it names', async () => {
        const store = renderForm(lineup as AnyComponent[]);
        await screen.findAllByLabelText('Name');
        fireEvent.change(name(0), { target: { value: 'Grace' } });
        expect(pending).toHaveLength(1);
        fireEvent.click(screen.getByRole('button', { name: 'Move Item 2 up' }));
        await answer(pending[0], { fields: { 'speakers.0.bio': { hidden: true } } });
        expect(name(1).value).toBe('Grace');
        expect(store.current.patches).toEqual({ 'speakers.1.bio': { hidden: true } });
    });
});

describe('a live field', () => {
    it("sends the form's state as it changes, and shows what the hook changed", async () => {
        const store = renderForm();
        fireEvent.change(screen.getByLabelText('Venue'), { target: { value: 'Toong' } });
        expect(pending).toHaveLength(1);
        expect(pending[0].body).toEqual({
            action: 'create',
            key: undefined,
            field: 'venue',
            state: { venue: 'Toong', capacity: null, notes: '', room: null },
        });
        await answer(pending[0], {
            state: { capacity: 120 },
            fields: { notes: { hidden: true }, room: { options: [{ value: 'loft', label: 'Loft' }] } },
        });
        expect(store.current.values.capacity).toBe(120);
        expect(screen.getByLabelText('Notes').closest('[hidden]')).not.toBeNull();
        expect(resolveForm(store.current.fields, store.current.values, 'create', store.current.patches).values).toEqual(
            {
                venue: 'Toong',
                capacity: 120,
                room: null,
            },
        );
        expect(store.current.patches.room?.options).toEqual([{ value: 'loft', label: 'Loft' }]);
    });

    it('drops an answer that a later change overtook', async () => {
        const store = renderForm();
        fireEvent.change(screen.getByLabelText('Venue'), { target: { value: 'Toong' } });
        fireEvent.change(screen.getByLabelText('Venue'), { target: { value: 'Dreamplex' } });
        expect(pending.map(({ body }) => body.state.venue)).toEqual(['Toong', 'Dreamplex']);
        await answer(pending[1], { state: { capacity: 80 } });
        await answer(pending[0], { state: { capacity: 120 } });
        expect(store.current.values.capacity).toBe(80);
    });

    it('keeps what the user edited while the answer was on its way', async () => {
        const store = renderForm();
        fireEvent.change(screen.getByLabelText('Venue'), { target: { value: 'Toong' } });
        fireEvent.change(screen.getByLabelText('Capacity'), { target: { value: '30' } });
        await answer(pending[0], { state: { capacity: 120, notes: 'Bring a badge' } });
        expect(store.current.values.capacity, 'the newer edit stands').toBe(30);
        expect(store.current.values.notes, 'a field the user left alone takes the answer').toBe('Bring a badge');
    });

    it('saves once a waiting change is sent and answered', async () => {
        const store = renderForm(components({ live: { debounce: 500 } }));
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        fireEvent.change(screen.getByLabelText('Venue'), { target: { value: 'Toong' } });
        expect(pending).toHaveLength(0);
        act(() => store.current.submit('post', '/admin/meetups'));
        expect(
            pending.map(({ body }) => body.state.venue),
            'the save sends the waiting change',
        ).toEqual(['Toong']);
        expect(post, 'and waits for its answer').not.toHaveBeenCalled();
        await answer(pending[0], { state: { capacity: 120 } });
        expect(post).toHaveBeenCalledOnce();
        expect(post.mock.calls[0][1]).toMatchObject({ venue: 'Toong', capacity: 120 });
    });

    it('saves once the reloads in flight have finished', () => {
        const store = renderForm();
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const reload = (name: 'start' | 'finish') =>
            act(() => {
                document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit: { method: 'get' } } }));
            });
        reload('start');
        act(() => store.current.submit('post', '/admin/meetups'));
        expect(post, 'the save waits for the reload').not.toHaveBeenCalled();
        reload('finish');
        expect(post).toHaveBeenCalledOnce();
    });

    it('waits for a save to finish before it sends a change', () => {
        renderForm();
        const fire = (name: 'start' | 'finish') =>
            act(() => {
                document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit: { method: 'post' } } }));
            });
        fire('start');
        fireEvent.change(screen.getByLabelText('Venue'), { target: { value: 'Toong' } });
        expect(pending).toHaveLength(0);
        fire('finish');
        expect(pending.map(({ body }) => body.state.venue)).toEqual(['Toong']);
    });

    it("offers the options that the hook set in place of a relationship's records", async () => {
        renderForm([
            ...components(),
            {
                component: 'Select',
                name: 'host_id',
                label: 'Host',
                required: false,
                relationship: { titleAttribute: 'name' },
            } as AnyComponent,
        ]);
        fireEvent.change(screen.getByLabelText('Venue'), { target: { value: 'Toong' } });
        await answer(pending[0], { fields: { host_id: { options: [{ value: '7', label: 'Toong staff' }] } } });
        fireEvent.click(await screen.findByRole('combobox', { name: 'Host' }));
        expect(await screen.findByRole('option', { name: 'Toong staff' })).toBeTruthy();
        expect(pending, 'the select searches no records').toHaveLength(1);
    });

    it('waits for the user to leave it', () => {
        renderForm(components({ live: { onBlur: true } }));
        const venue = screen.getByLabelText('Venue');
        fireEvent.change(venue, { target: { value: 'Toong' } });
        expect(pending).toHaveLength(0);
        fireEvent.blur(venue);
        expect(pending).toHaveLength(1);
        fireEvent.blur(venue);
        expect(pending).toHaveLength(1);
    });

    it('waits for the user to stop typing', () => {
        vi.useFakeTimers();
        renderForm(components({ live: { debounce: 500 } }));
        fireEvent.change(screen.getByLabelText('Venue'), { target: { value: 'To' } });
        fireEvent.change(screen.getByLabelText('Venue'), { target: { value: 'Toong' } });
        expect(pending).toHaveLength(0);
        act(() => vi.advanceTimersByTime(500));
        expect(pending.map(({ body }) => body.state.venue)).toEqual(['Toong']);
    });

    it('sends nothing from a field that has no hook', () => {
        renderForm(components({}));
        fireEvent.change(screen.getByLabelText('Venue'), { target: { value: 'Toong' } });
        expect(pending).toHaveLength(0);
    });
});

describe('a field with live validation', () => {
    /** Renders a create form that saves to the staff's store, and returns the requests that it sends. */
    function renderStaffForm(email: Record<string, unknown>) {
        const sent: Request[] = [];
        vi.spyOn(globalThis, 'fetch').mockImplementation((input, init) => {
            sent.push(new Request(new URL(input as string, 'https://theforge.test'), init));
            return new Promise(() => {});
        });
        const schema = [
            { component: 'TextInput', name: 'name', label: 'Name', required: true },
            { component: 'TextInput', name: 'email', label: 'Email', required: true, ...email },
        ] as AnyComponent[];
        function Form() {
            const store = useFormStore(schema, 'create', undefined, { method: 'post', url: '/admin/staff' });
            return <FormRenderer store={store} resourceUrl="/admin/staff" />;
        }
        render(<Form />);
        return sent;
    }

    it('asks the server to validate it alone once the user leaves it', async () => {
        const sent = renderStaffForm({ liveValidation: true });
        const email = screen.getByLabelText('Email');
        fireEvent.change(email, { target: { value: 'ada@theforge.test' } });
        expect(sent, 'nothing goes while the user types').toHaveLength(0);
        await act(async () => fireEvent.blur(email));
        expect(sent).toHaveLength(1);
        expect(sent[0].url).toBe('https://theforge.test/admin/staff');
        expect(sent[0].method).toBe('POST');
        expect(sent[0].headers.get('Precognition')).toBe('true');
        expect(sent[0].headers.get('Precognition-Validate-Only')).toBe('email');
    });

    it('leaves a field without it to the save', async () => {
        const sent = renderStaffForm({});
        const email = screen.getByLabelText('Email');
        fireEvent.change(email, { target: { value: 'ada@theforge.test' } });
        await act(async () => fireEvent.blur(email));
        expect(sent).toHaveLength(0);
    });
});

describe('mergePatches', () => {
    it("keeps each field's keys that a later answer leaves out", () => {
        expect(
            mergePatches(
                { notes: { hidden: true, required: true } },
                { notes: { hidden: false }, room: { disabled: true } },
            ),
        ).toEqual({ notes: { hidden: false, required: true }, room: { disabled: true } });
    });
});
