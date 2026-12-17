import { describe, expect, it, vi } from 'vitest';
import type { FormField } from './components';
import { changeField, fieldReader, leaveField, type FormSnapshot, type FormStore } from './form-store';

const field = (rest: object = {}) =>
    ({ component: 'TextInput', name: 'title', label: 'Title', required: false, ...rest }) as FormField;

function fakeStore(fields: FormField[] = [], values: FormSnapshot['values'] = {}) {
    const calls = { setValue: vi.fn(), updateState: vi.fn(), flushState: vi.fn(), validateField: vi.fn() };
    return { calls, store: { ...calls, getSnapshot: () => ({ fields, values }) } as unknown as FormStore };
}

describe('changeField', () => {
    it('writes the value, and sends the form as the field is live', () => {
        const { calls, store } = fakeStore();
        changeField(store, field(), 'a');
        expect(calls.setValue).toHaveBeenCalledWith('title', 'a');
        expect(calls.updateState).not.toHaveBeenCalled();

        changeField(store, field({ live: {} }), 'b');
        changeField(store, field({ live: { debounce: 500 } }), 'c');
        changeField(store, field({ live: { onBlur: true } }), 'd');
        expect(calls.updateState.mock.calls).toEqual([
            ['title', undefined],
            ['title', 500],
            ['title', Infinity],
        ]);
    });

    it('clears a searched choice whose options came from the value before', () => {
        const select = (rest: object) => field({ component: 'Select', nullable: true, ...rest });
        const type = select({ name: 'lead_type' });
        const { calls, store } = fakeStore(
            [
                type,
                select({ name: 'lead_id', optionsFrom: 'lead_type', searchResults: true }),
                select({ name: 'room_ids', optionsFrom: ['lead_type', 'floor'], searchResults: true, multiple: true }),
                // Its loaded options tell whether its choice still stands.
                select({ name: 'section_id', optionsFrom: 'lead_type' }),
                select({ name: 'owner_id', searchResults: true }),
            ],
            { lead_type: 'post', lead_id: 3, room_ids: ['1'], section_id: 5, owner_id: 7 },
        );
        changeField(store, type, 'post');
        expect(calls.setValue.mock.calls).toEqual([['lead_type', 'post']]);
        changeField(store, type, 'meetup');
        expect(calls.setValue.mock.calls.slice(1)).toEqual([
            ['lead_type', 'meetup'],
            ['lead_id', null],
            ['room_ids', []],
        ]);
    });
});

describe('leaveField', () => {
    it('sends what waited for the user to leave, and validates a field with live validation', () => {
        const { calls, store } = fakeStore();
        leaveField(store, field({ live: {} }), 'create');
        expect(calls.flushState).not.toHaveBeenCalled();
        expect(calls.validateField).not.toHaveBeenCalled();

        leaveField(store, field({ live: { onBlur: true }, liveValidation: true }), 'create');
        expect(calls.flushState).toHaveBeenCalledWith('title');
        expect(calls.validateField).toHaveBeenCalledWith('title');
    });
});

describe('fieldReader', () => {
    it("answers the same object until the field's value, state, error, patch or suggestion changes", () => {
        const shown = {
            fields: [],
            values: { title: 'a' },
            states: new Map(),
            errors: {},
            patches: {},
            suggestions: {},
            locale: null,
        };
        let form = shown as unknown as FormSnapshot;
        const getField = fieldReader(() => form);
        const first = getField('title');
        expect(first).toEqual({
            value: 'a',
            state: { hidden: false, required: false, disabled: false },
            error: undefined,
            patch: undefined,
            suggestion: undefined,
        });

        form = {
            ...form,
            values: { title: 'a', slug: 'b' },
            states: new Map([['title', { hidden: false, required: false, disabled: false }]]),
        };
        expect(getField('title')).toBe(first);
        form = { ...form, errors: { title: 'Taken.' } };
        const taken = getField('title');
        expect(taken).toEqual({ ...first, error: 'Taken.' });
        const suggestion = { value: 'Async Rust', label: 'Async Rust' };
        form = { ...form, suggestions: { title: suggestion } };
        expect(getField('title')).toEqual({ ...taken, suggestion });
    });
});
