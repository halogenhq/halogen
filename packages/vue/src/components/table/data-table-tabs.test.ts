// @vitest-environment jsdom
import type { TableTab } from '@halogenhq/core';
import { checkPattern } from '@ui-sdk/core/testing';
import { screen } from '@testing-library/vue';
import { cleanup, render } from '@/test/draw';
import { defineComponent, h, ref } from 'vue';
import { afterEach, describe, it } from 'vitest';
import DataTableTabs from '@/components/table/data-table-tabs.vue';
import { Tabs as TabsRoot, TabsContent } from '@/components/ui/tabs';

afterEach(cleanup);

const tabs = [
    { name: 'all', label: 'All' },
    { name: 'drafts', label: 'Drafts', badgeCount: true, badgeColor: 'warning' },
    { name: 'scheduled', label: 'Scheduled' },
] as TableTab[];

// The list's tabs over the tab that the list's URL names, which opening another visits, beside the list.
const Tabs = defineComponent(
    ({ onChange }: { onChange: (name: string) => void }) => {
        const value = ref('all');
        const open = (name: string | null) => {
            if (name === null) return;
            onChange(name);
            value.value = name;
        };
        return () =>
            h(TabsRoot, { 'data-testid': 'tabs', value: value.value, 'onUpdate:value': open } as object, () => [
                h(DataTableTabs, { tabs, active: value.value, counts: { drafts: 4 }, label: 'Posts' }),
                h(TabsContent, { value: value.value }, () => h('p', null, `The ${value.value} posts`)),
            ]);
    },
    { props: ['onChange'] },
);

describe('DataTableTabs', () => {
    it("follows WAI-ARIA's tabs pattern, with the list as the panel its tabs control", async () => {
        await render(() => h(Tabs, { onChange: () => {} }));
        await checkPattern(screen.getByTestId('tabs'), 'tabs');
    });
});
