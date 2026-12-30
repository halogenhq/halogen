// @vitest-environment jsdom
import type { TableTab } from '@halogenhq/core';
import { checkPattern } from '@ui-sdk/core/testing';
import { act, cleanup, render, screen } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, describe, it } from 'vitest';
import { DataTableTabs } from '@/components/table/data-table-tabs';
import { Tabs as TabsRoot, TabsContent } from '@/components/ui/tabs';

afterEach(cleanup);

const tabs = [
    { name: 'all', label: 'All' },
    { name: 'drafts', label: 'Drafts', badgeCount: true, badgeColor: 'warning' },
    { name: 'scheduled', label: 'Scheduled' },
] as TableTab[];

// The list's tabs over the tab that the list's URL names, which opening another visits, beside the list.
function Tabs({ onChange }: { onChange: (name: string) => void }) {
    const [value, setValue] = useState('all');
    return (
        <TabsRoot
            data-testid="tabs"
            value={value}
            onValueChange={(name) => {
                if (name === null) return;
                onChange(name);
                setValue(name);
            }}
        >
            <DataTableTabs tabs={tabs} active={value} counts={{ drafts: 4 }} label="Posts" />
            <TabsContent value={value}>
                <p>The {value} posts</p>
            </TabsContent>
        </TabsRoot>
    );
}

describe('DataTableTabs', () => {
    it("follows WAI-ARIA's tabs pattern, with the list as the panel its tabs control", async () => {
        render(<Tabs onChange={() => {}} />);
        await act(async () => {
            await checkPattern(screen.getByTestId('tabs'), 'tabs');
        });
    });
});
