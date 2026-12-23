// @vitest-environment jsdom
import type { TableTab } from '@halogenhq/core';
import { checkPattern } from '@ui-sdk/core/testing';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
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
    it('names its list by what it lists, and opens a tab with its count beside its label', () => {
        const onChange = vi.fn();
        render(<Tabs onChange={onChange} />);
        expect(screen.getByRole('tablist', { name: 'Posts tabs' })).toBeTruthy();
        expect(screen.getByRole('tab', { name: 'All' }).getAttribute('aria-selected')).toBe('true');
        const drafts = screen.getByRole('tab', { name: /^Drafts/ });
        expect(drafts.textContent).toBe('Drafts4');
        fireEvent.click(drafts);
        expect(onChange).toHaveBeenCalledWith('drafts');
        expect(drafts.getAttribute('aria-selected')).toBe('true');
        const panel = screen.getByRole('tabpanel', { name: /^Drafts/ });
        expect(drafts.getAttribute('aria-controls')).toBe(panel.id);
        expect(panel.textContent).toBe('The drafts posts');
    });

    it('marks the tabs, each tab and its badge with the frozen CSS hooks, the open tab active', () => {
        render(<Tabs onChange={() => {}} />);
        const list = screen.getByRole('tablist', { name: 'Posts tabs' });
        expect(list.hasAttribute('data-halogen-tabs')).toBe(true);
        const all = screen.getByRole('tab', { name: 'All' });
        const drafts = screen.getByRole('tab', { name: /^Drafts/ });
        expect(all.getAttribute('data-halogen-tab')).toBe('all');
        expect(all.getAttribute('data-halogen-state')).toBe('active');
        expect(drafts.getAttribute('data-halogen-state')).toBe('inactive');
        expect(screen.getByText('4').closest('[data-halogen-badge]')?.getAttribute('data-halogen-color')).toBe(
            'warning',
        );
        fireEvent.click(drafts);
        expect(drafts.getAttribute('data-halogen-state')).toBe('active');
        expect(all.getAttribute('data-halogen-state')).toBe('inactive');
    });

    it("reads a badge's count past the table's count limit as the limit and more", () => {
        render(
            <TabsRoot value="all">
                <DataTableTabs tabs={tabs} active="all" counts={{ drafts: 10_001 }} countLimit={10_000} label="Posts" />
            </TabsRoot>,
        );
        expect(screen.getByRole('tab', { name: /^Drafts/ }).textContent).toBe('Drafts10000+');
    });

    it('reads a count up to the limit as it is', () => {
        render(
            <TabsRoot value="all">
                <DataTableTabs tabs={tabs} active="all" counts={{ drafts: 10_000 }} countLimit={10_000} label="Posts" />
            </TabsRoot>,
        );
        expect(screen.getByRole('tab', { name: /^Drafts/ }).textContent).toBe('Drafts10000');
    });

    it('draws line tabs, whose counts are status badges, colored only by their badge color', () => {
        render(
            <TabsRoot value="all">
                <DataTableTabs
                    tabs={[...tabs, { name: 'review', label: 'In review', badgeCount: true } as TableTab]}
                    active="all"
                    counts={{ drafts: 4, review: 2 }}
                    label="Posts"
                />
            </TabsRoot>,
        );
        expect(screen.getByRole('tablist', { name: 'Posts tabs' }).getAttribute('data-variant')).toBe('line');
        const color = (count: string) =>
            screen.getByText(count).closest('[data-halogen-badge]')?.getAttribute('data-halogen-color');
        expect(color('4')).toBe('warning');
        expect(color('2')).toBe('gray');
    });

    it('draws an empty tab’s count gray, whatever its badge color', () => {
        render(
            <TabsRoot value="all">
                <DataTableTabs tabs={tabs} active="all" counts={{ drafts: 0 }} label="Posts" />
            </TabsRoot>,
        );
        expect(screen.getByText('0').closest('[data-halogen-badge]')?.getAttribute('data-halogen-color')).toBe('gray');
    });

    it("follows WAI-ARIA's tabs pattern, with the list as the panel its tabs control", async () => {
        render(<Tabs onChange={() => {}} />);
        await act(async () => {
            await checkPattern(screen.getByTestId('tabs'), 'tabs');
        });
    });
});
