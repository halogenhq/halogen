// @vitest-environment jsdom
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { FieldState } from './expr';
import { focusFirstEmpty } from './focus-first-empty';
import type { FormStore } from './form-store';

function form(values: Record<string, unknown>, states: Record<string, Partial<FieldState>> = {}): FormStore {
    const fields = Object.keys(values).map((name) => ({ name }));
    return {
        getSnapshot: () => ({ fields, values, states: new Map(Object.entries(states)) }),
    } as unknown as FormStore;
}

const touch = (matches: boolean) => vi.stubGlobal('matchMedia', () => ({ matches }));

beforeEach(() => {
    document.body.innerHTML = '<input id="title"><input id="slug"><input id="tags">';
    touch(false);
});

describe('focusFirstEmpty', () => {
    it('passes over the fields that hold a value, hide or are disabled', () => {
        const states = { slug: { hidden: true } };
        expect(focusFirstEmpty(form({ title: 'Rust', slug: '', tags: [] }, states))).toBe(true);
        expect(document.activeElement?.id).toBe('tags');
    });

    it("answers that nothing took the focus when the field's control isn't there yet, or on a touch screen", () => {
        expect(focusFirstEmpty(form({ body: null, title: '' }))).toBe(false);
        touch(true);
        expect(focusFirstEmpty(form({ title: '' }))).toBe(false);
        expect(document.activeElement).toBe(document.body);
    });
});
