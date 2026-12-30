// @vitest-environment jsdom
import type { TableTab } from '@halogenhq/core';
import { checkPattern } from '@ui-sdk/core/testing';
import { screen } from '@testing-library/svelte';
import { box, cleanup, render } from '@/test/draw.svelte';
import { component, part } from '@/test/parts';
import { afterEach, describe, it } from 'vitest';
import DataTableTabs from '@/components/table/data-table-tabs.svelte';
import { Tabs as TabsRoot, TabsContent } from '@/components/ui/tabs';

afterEach(cleanup);

const tabs = [
    { name: 'all', label: 'All' },
    { name: 'drafts', label: 'Drafts', badgeCount: true, badgeColor: 'warning' },
    { name: 'scheduled', label: 'Scheduled' },
] as TableTab[];

// The list's tabs over the tab that the list's URL names, which opening another visits, beside the list.
const Tabs = component(({ onChange }: { onChange: (name: string) => void }) => {
    const value = box('all');
    const open = (name: string | null) => {
        if (name === null) return;
        onChange(name);
        value.current = name;
    };
    return () =>
        part(TabsRoot, { 'data-testid': 'tabs', value: value.current, onValueChange: open }, () => [
            part(DataTableTabs, { tabs, active: value.current, counts: { drafts: 4 }, label: 'Posts' }),
            part(TabsContent, { value: value.current }, () => part('p', null, `The ${value.current} posts`)),
        ]);
});

describe('DataTableTabs', () => {
    it("follows WAI-ARIA's tabs pattern, with the list as the panel its tabs control", async () => {
        await render(() => part(Tabs, { onChange: () => {} }));
        await checkPattern(screen.getByTestId('tabs'), 'tabs');
    });
});
