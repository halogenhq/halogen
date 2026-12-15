import { describe, expect, it, vi } from 'vitest';
import type { FormField } from './components';
import { changeField, fieldReader, leaveField, type FormSnapshot, type FormStore } from './form-store';

const field = (rest: object = {}) =>
    ({ component: 'TextInput', name: 'title', label: 'Title', required: false, ...rest }) as FormField;

function fakeStore() {
    const calls = { setValue: vi.fn(), updateState: vi.fn(), flushState: vi.fn(), validateField: vi.fn() };
    return { calls, store: calls as unknown as FormStore };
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
    it("answers the same object until the field's value, state, error or patch changes", () => {
        const shown = { values: { title: 'a' }, states: new Map(), errors: {}, patches: {} };
        let form = shown as unknown as FormSnapshot;
        const getField = fieldReader(() => form);
        const first = getField('title');
        expect(first).toEqual({
            value: 'a',
            state: { hidden: false, required: false, disabled: false },
            error: undefined,
            patch: undefined,
        });

        form = {
            ...form,
            values: { title: 'a', slug: 'b' },
            states: new Map([['title', { hidden: false, required: false, disabled: false }]]),
        };
        expect(getField('title')).toBe(first);
        form = { ...form, errors: { title: 'Taken.' } };
        expect(getField('title')).toEqual({ ...first, error: 'Taken.' });
    });
});
