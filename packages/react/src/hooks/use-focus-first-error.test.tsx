// @vitest-environment jsdom
import { afterEach, describe, expect, it } from 'vitest';
import { focusError } from '@/hooks/use-focus-first-error';

const field = (name: string, control: string) => `<div data-halogen-field="${name}">${control}</div>`;
const invalid = (id: string, more = '') => `<input id="${id}" aria-invalid="true" ${more} />`;

afterEach(() => void (document.body.innerHTML = ''));

describe('focusError', () => {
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
