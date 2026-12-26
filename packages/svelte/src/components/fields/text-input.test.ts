// @vitest-environment jsdom
import type { FieldBase } from '@halogenhq/core';
import { screen } from '@testing-library/svelte';
import { textOf } from '@/test/events';
import { cleanup } from '@/test/draw.svelte';
import { afterEach, describe, expect, it } from 'vitest';
import { part } from '@/test/parts';
import TextInputField from '@/components/fields/text-input.svelte';
import { base, classes, controlled, field } from '@/test/fields';

afterEach(cleanup);

describe('TextInputField', () => {
    it('is as wide as a number, an amount of money or a short code needs, and other text spans its column', () => {
        const width = (component: FieldBase) => {
            controlled(null, (props) => part(TextInputField, { component, ...props }));
            const input = screen.getByLabelText('Title');
            const box = input.closest<HTMLElement>('[data-slot="input-group"]') ?? input;
            const shown = box.className;
            cleanup();
            return shown;
        };
        expect(width({ ...base, type: 'number', suffix: 'min' } as FieldBase)).toContain('max-w-32');
        expect(width({ ...base, type: 'number', currency: 'VND' } as FieldBase)).toContain('max-w-52');
        expect(width({ ...base, maxLength: 2 } as FieldBase)).toContain('max-w-32');
        expect(width(base)).not.toContain('max-w-field');
        // A narrower column narrows it too.
        expect(width({ ...base, maxLength: 2 } as FieldBase)).toContain('w-full');
    });
});

describe('TextInputField on a number column', () => {
    const integer = { ...base, type: 'number' as const, inputMode: 'numeric' as const };

    it('puts the symbol before the amount where the locale writes it there', () => {
        const component = { ...integer, currency: 'VND' };
        controlled(2500000, (props) => part(TextInputField, { component, ...props }));
        const input = screen.getByLabelText('Title');
        expect(input).toHaveProperty('value', '2,500,000');
        const group = input.closest('[data-slot=input-group]');
        expect(textOf(group?.querySelector('[data-align=inline-start]'))).toBe('₫');
    });
});

describe("TextInputField's details", () => {
    it("shows a text prefix and suffix as the group's add-ons, at its start and its end", () => {
        const component = { ...base, prefix: 'theforge.test/', suffix: '.html' };
        controlled('', (props) => part(TextInputField, { component, ...props }));
        const align = (text: string) =>
            screen.getByText(text).closest('[data-slot="input-group-addon"]')?.getAttribute('data-align');
        expect([align('theforge.test/'), align('.html')]).toEqual(['inline-start', 'inline-end']);
    });
});

describe("a field's control takes the density's height", () => {
    it('as a text input, with or without an affix', () => {
        field('Hello', (props) => part(TextInputField, { component: base, ...props }));
        expect(classes(screen.getByLabelText('Title'))).toContain('h-8');
        cleanup();
        field('Hello', (props) => part(TextInputField, { component: { ...base, prefix: '/' } as FieldBase, ...props }));
        expect(classes(screen.getByLabelText('Title').closest('[data-slot="input-group"]'))).toContain('h-8');
    });
});
