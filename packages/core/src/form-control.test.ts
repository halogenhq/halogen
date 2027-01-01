// @vitest-environment jsdom
import { afterEach, describe, expect, it } from 'vitest';
import type { FormField } from './components';
import { focusError, inGroup, inlineLabel } from './form-control';

describe('focusError', () => {
    const field = (name: string, control: string) => `<div data-halogen-field="${name}">${control}</div>`;
    const invalid = (id: string, more = '') => `<input id="${id}" aria-invalid="true" ${more} />`;

    afterEach(() => void (document.body.innerHTML = ''));

    it('goes from one field with an error to the next, and from the last to the first', () => {
        document.body.innerHTML =
            field('title', invalid('title')) +
            field('email', '<input id="email" />') +
            field('hidden', invalid('hidden', 'disabled')) +
            field('level', invalid('open', 'type="radio"') + invalid('closed', 'type="radio"')) +
            field('body', invalid('body'));
        const visited = Array.from({ length: 4 }, () => {
            focusError(document.body, document.activeElement);
            return document.activeElement?.id;
        });
        expect(visited).toEqual(['title', 'open', 'body', 'title']);
        focusError(document.body, document.getElementById('email'));
        expect(document.activeElement?.id).toBe('open');
    });
});

it("leaves a fused field's label to screen readers, and puts a label beside the control where either asks for it", () => {
    const title = { component: 'TextInput', name: 'title', label: 'Title', required: false } as FormField;
    expect(inGroup(title, {})).toBe(title);
    expect(inGroup(title, { fused: true })).toEqual({ ...title, hiddenLabel: true });
    expect(inlineLabel(title, {})).toBeUndefined();
    expect(inlineLabel({ ...title, inlineLabel: true }, {})).toBe('inline-label');
    expect(inlineLabel(title, { inlineLabel: true })).toBe('inline-label');
});
