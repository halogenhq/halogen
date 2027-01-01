// @vitest-environment jsdom
import type { Component as SchemaComponent, EntryComponent } from '@halogenhq/core';
import { describe, expect, it } from 'vitest';
import { h, nextTick, shallowRef, type Component, type Slots } from 'vue';
import { EntryView } from '@/components/entries/entry';
import type { EntrySchema } from '@/components/entries/repeatable-entry';
import { render as mount } from '@/test/render';

// Draws what `props` holds, which `rerender` replaces.
function render(component: Component, props: object, slots?: Record<string, (scope: never) => unknown>) {
    const given = shallowRef(props);
    const mounted = mount(() => () => h(component, given.value, slots as Slots));
    const rerender = async (next: object) => {
        given.value = next;
        await nextTick();
    };
    return { container: mounted.container, rerender };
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
        render(
            EntryView,
            { component: talks, value: [{ values: { minutes: 45 }, urls: {} }] },
            {
                schema: ({ components }: EntrySchema) => {
                    rendered.push(...components);
                    return null;
                },
            },
        );
        expect(rendered).toMatchObject([{ name: 'minutes', hiddenLabel: true, alignment: 'end' }]);
    });
});
