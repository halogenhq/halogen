// @vitest-environment jsdom
import type { Component as SchemaComponent, EntryComponent } from '@halogenhq/core';
import { describe, expect, it } from 'vitest';
import { createRawSnippet, type Component } from 'svelte';
import { EntryView } from '@/components/entries/entry';
import { render as mount } from '@/test/render';

function render(component: Component<any>, props: object) {
    const mounted = mount(component, props);
    return mounted;
}

describe('an entry’s presentation', () => {
    it('aligns a table column’s cells as its header', () => {
        const talks = {
            component: 'RepeatableEntry',
            name: 'talks',
            label: 'Talks',
            columns: {},
            grid: {},
            children: [{ component: 'TextEntry', name: 'minutes', label: 'Minutes' }],
            table: [{ label: 'Minutes', alignment: 'end' }],
        } as unknown as EntryComponent;
        const rendered: SchemaComponent[] = [];
        const schema = createRawSnippet<[SchemaComponent[]]>((components) => {
            rendered.push(...components());
            return { render: () => '<span></span>' };
        });
        render(EntryView, { component: talks, value: [{ values: { minutes: 45 }, urls: {} }], schema });
        expect(rendered).toMatchObject([{ name: 'minutes', hiddenLabel: true, alignment: 'end' }]);
    });
});
