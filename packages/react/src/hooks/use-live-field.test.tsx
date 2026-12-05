// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { http } from '@inertiajs/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { FormRenderer } from '@/components/form-renderer';
import { mergePatches, resolveForm, useFormStore, type FormStore, type LiveEndpoint } from '@/lib/form-store';
import type { AnyComponent, FormStatePatch } from '@/types';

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
