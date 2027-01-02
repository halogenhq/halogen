import { describe, expect, expectTypeOf, it } from 'vitest';
import {
    BUILTINS,
    entrySpan,
    isPresented,
    placement,
    shownFields,
    unreachable,
    type EntryComponent,
    type FieldComponent,
} from './components';
import type { BuiltinComponent, Component, FieldBase } from './contract.gen';

const base: FieldBase = { name: 'field', label: 'Field', required: false };

function field(component: FieldComponent['component'], props: Partial<FieldComponent> = {}): FieldComponent {
    return { ...base, ...props, component } as FieldComponent;
}

describe('BUILTINS', () => {
    it('names every built-in of the contract', () => {
        expectTypeOf<(typeof BUILTINS)[number]>().toEqualTypeOf<BuiltinComponent['component']>();
    });
});

describe('entrySpan', () => {
    it('gives a short fact one column, and long text, a list, code and nested records all of them', () => {
        const span = (component: EntryComponent['component'], props = {}) =>
            entrySpan({ component, name: 'entry', label: 'Entry', ...props } as EntryComponent);
        for (const component of [
            'TextEntry',
            'IconEntry',
            'ColorEntry',
            'ImageEntry',
            'ProgressEntry',
            'SparklineEntry',
        ] as const) {
            expect(span(component)).toBe(1);
        }
        for (const component of ['KeyValueEntry', 'RepeatableEntry', 'CodeEntry'] as const) {
            expect(span(component)).toBe('full');
        }
        for (const props of [{ html: true }, { list: true }, { bulleted: true }, { lineClamp: 3 }]) {
            expect(span('TextEntry', props)).toBe('full');
        }
    });
});

describe('placement', () => {
    it("places a built-in in its parent's grid, but a tab or a step, which has no place of its own", () => {
        const section = { component: 'Section', heading: 'Story', children: [], columnSpan: { default: 2 } };
        expect(placement(section as unknown as BuiltinComponent)).toBe(section);
        expect(placement({ component: 'Tab', label: 'One', children: [] } as unknown as BuiltinComponent)).toEqual({});
        expect(placement({ component: 'Step', label: 'One', children: [] } as unknown as BuiltinComponent)).toEqual({});
    });
});

describe('unreachable', () => {
    it('names the built-in that a renderer has no case for', () => {
        const component = { component: 'Unknown' } as never;
        expect(() => unreachable(component)).toThrow('Unhandled built-in component {"component":"Unknown"}');
    });
});

describe('isPresented', () => {
    it("leaves a choice whose options other fields' values give to the field, which loads them", () => {
        for (const component of ['CheckboxList', 'Radio', 'ToggleButtons'] as const) {
            expect(isPresented(field(component, { options: [] }))).toBe(true);
            expect(isPresented(field(component, { optionsFrom: 'country' }))).toBe(false);
        }
    });
});

describe('shownFields', () => {
    it("finds the page's fields inside layouts", () => {
        const components: Component[] = [
            field('TextInput', { name: 'title' }),
            field('TextInput', { name: 'password', type: 'password', hiddenOn: ['edit'] }),
            {
                component: 'Section',
                heading: 'Meta',
                children: [
                    { component: 'Grid', columns: 2, children: [field('Toggle', { name: 'published' })] },
                    { component: 'TextEntry', name: 'created_at', label: 'Created at' },
                ],
            } as Component,
            {
                component: 'Group',
                children: [
                    { component: 'Callout', heading: 'Note' },
                    {
                        component: 'Fieldset',
                        label: 'Stats',
                        columns: {},
                        children: [field('TextInput', { name: 'views' })],
                    },
                ],
            } as Component,
            { component: 'acme::Rating', name: 'rating' } as Component,
            {
                component: 'Postcard',
                custom: 'layout',
                props: { stamp: 'Hà Nội' },
                children: [{ component: 'MapPicker', custom: 'field', name: 'location', label: 'Where', props: {} }],
            } as Component,
        ];
        expect(shownFields(components, 'create').map(({ name }) => name)).toEqual([
            'title',
            'password',
            'published',
            'views',
            'location',
        ]);
        expect(shownFields(components, 'edit').map(({ name }) => name)).toEqual([
            'title',
            'published',
            'views',
            'location',
        ]);
    });
});
