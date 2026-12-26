import { describe, expect, it } from 'vitest';
import type { Component } from './contract.gen';
import type { FieldState } from './expr';
import {
    fieldNames,
    hasSections,
    isCardHidden,
    isHidden,
    isToggleRow,
    linkedHeadings,
    sectionHeadings,
    tabCount,
} from './form-layout';
import type { FormStore } from './form-store';
import type { FormValues } from './form-values';

const component = (value: object) => value as Component;
const input = (name: string, rest: object = {}) => component({ component: 'TextInput', name, label: name, ...rest });
const section = (heading: string, children: Component[], rest: object = {}) =>
    component({ component: 'Section', heading, children, ...rest });

function form(hidden: string[] = [], submitted: FormValues = {}, actions: string[] = []): FormStore {
    const states = new Map<string, Partial<FieldState>>(hidden.map((name) => [name, { hidden: true }]));
    return {
        getSnapshot: () => ({ states, submitted }),
        actionState: ({ name }: { name: string }) => (actions.includes(name) ? {} : undefined),
    } as unknown as FormStore;
}

describe('the sections of a settings page', () => {
    it('counts one that hides, so that the page keeps its shape', () => {
        const hidden = section('SEO', [input('title')], { visibleWhen: { field: 'status', op: 'eq', value: 'live' } });
        expect(hasSections([input('name')], 'edit')).toBe(false);
        expect(hasSections([component({ component: 'Grid', columns: {}, children: [hidden] })], 'edit')).toBe(true);
    });

    it('links to them from the third on', () => {
        expect(linkedHeadings([undefined, 'Update password'])).toEqual([]);
        expect(linkedHeadings(['Your details', 'Update password', null])).toEqual([]);
        expect(linkedHeadings(['Your details', 'Update password', false, 'Delete account'])).toHaveLength(3);
    });
});

describe('isHidden', () => {
    const seo = section('SEO', [input('title'), section('Social', [input('image')])]);

    it('hides a layout once every component in it hides', () => {
        expect(isHidden(seo, form(['title']), 'edit')).toBe(false);
        expect(isHidden(seo, form(['title', 'image']), 'edit')).toBe(true);
        expect(isHidden(section('Empty', []), form(), 'edit')).toBe(false);
    });

    it("follows a layout's own condition over what the form submits", () => {
        const conditional = section('SEO', [input('title')], {
            visibleWhen: { field: 'status', op: 'eq', value: 'published' },
        });
        expect(isHidden(conditional, form([], { status: 'draft' }), 'edit')).toBe(true);
        expect(isHidden(conditional, form([], { status: 'published' }), 'edit')).toBe(false);
    });

    it('hides a row of actions none of which shows', () => {
        const actions = component({ component: 'Actions', actions: [{ name: 'slug' }, { name: 'preview' }] });
        expect(isHidden(actions, form(), 'edit')).toBe(true);
        expect(isHidden(actions, form([], {}, ['preview']), 'edit')).toBe(false);
    });

    it('hides a hidden field, and a card of nothing else', () => {
        const hidden = component({ component: 'Hidden', name: 'token' });
        expect(isHidden(hidden, form(), 'edit')).toBe(true);
        expect(isCardHidden({ components: [hidden], fills: false, framed: true }, form(), 'edit')).toBe(true);
        expect(isCardHidden({ components: [hidden, input('title')], fills: false, framed: true }, form(), 'edit')).toBe(
            false,
        );
    });
});

describe('sectionHeadings', () => {
    it("names the sections that show, inside layouts or not, and none of a related record's", () => {
        const components = [
            section('Content', [section('Media', [input('image')])]),
            component({ component: 'Grid', children: [section('SEO', [input('title')])] }),
            component({
                component: 'Group',
                relationship: { name: 'author' },
                children: [section('Author', [input('name')])],
            }),
        ];
        expect(sectionHeadings(components, form(), 'edit')).toEqual(['Content', 'Media', 'SEO']);
        expect(sectionHeadings(components, form(['title']), 'edit')).toEqual(['Content', 'Media']);
    });
});

describe('tabCount', () => {
    it("counts what the user picked for the tab's relationship", () => {
        const tab = { component: 'Tab' as const, key: 'tags', label: 'Tags', children: [] };
        expect(tabCount(tab, {})).toBeUndefined();
        expect(tabCount({ ...tab, badgeCount: 'tags' }, { tags: ['1', '2'] })).toBe(2);
        expect(tabCount({ ...tab, badgeCount: 'tags' }, { tags: null })).toBe(0);
    });
});

describe('fieldNames', () => {
    it('lists the fields of every layout', () => {
        expect(fieldNames([input('title'), section('SEO', [input('slug')])], 'edit')).toEqual(['title', 'slug']);
    });
});

describe('isToggleRow', () => {
    const toggle = (rest: object = {}) => component({ component: 'Toggle', name: 'featured', ...rest });

    it('is a toggle that spans its grid at every size', () => {
        expect(isToggleRow(toggle(), 'full')).toBe(true);
        expect(isToggleRow(toggle(), 1)).toBe(false);
        expect(isToggleRow(toggle({ columnSpan: { default: 'full' } }), 1)).toBe(true);
        expect(isToggleRow(toggle({ columnSpan: { default: 'full', md: 1 } }), 'full')).toBe(false);
        expect(isToggleRow(toggle({ inline: false }), 'full')).toBe(false);
        expect(isToggleRow(input('title'), 'full')).toBe(false);
    });
});
