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
        expect(screen.getByText('4').className).toContain('text-warning-text');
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
        // The first label starts at the table's edge, and the selected tab's bar with it.
        expect(list.className.split(' ')).toContain('tab-row');
        const all = screen.getByRole('tab', { name: 'All' });
        expect(all.matches("[data-slot='tabs-tab'][data-orientation='horizontal']")).toBe(true);
        const drafts = screen.getByRole('tab', { name: /^Drafts/ });
        expect(all.getAttribute('data-halogen-tab')).toBe('all');
        expect(all.getAttribute('data-halogen-state')).toBe('active');
        expect(drafts.getAttribute('data-halogen-state')).toBe('inactive');
        expect(screen.getByText('4').getAttribute('data-halogen-badge')).toBe('');
        expect(screen.getByText('4').getAttribute('data-halogen-color')).toBe('warning');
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

    // P72 audits 7 and 13: one tab style, the line, and a count as a small rounded rectangle rather than a pill.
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
        const colored = screen.getByText('4');
        expect(colored.className.split(' ')).toContain('status-badge');
        expect(colored.className).not.toContain('rounded-4xl');
        expect(colored.hasAttribute('data-slot')).toBe(false);
        const plain = screen.getByText('2');
        expect(plain.className).toContain('bg-gray-subtle');
        expect(plain.hasAttribute('data-halogen-color')).toBe(false);
    });

    it('draws an empty tab’s count gray, whatever its badge color', () => {
        render(
            <TabsRoot value="all">
                <DataTableTabs tabs={tabs} active="all" counts={{ drafts: 0 }} label="Posts" />
            </TabsRoot>,
        );
        const empty = screen.getByText('0');
        expect(empty.className).toContain('bg-gray-subtle');
        expect(empty.className).not.toContain('bg-warning-subtle');
        expect(empty.hasAttribute('data-halogen-color')).toBe(false);
    });

    it("follows WAI-ARIA's tabs pattern, with the list as the panel its tabs control", async () => {
        render(<Tabs onChange={() => {}} />);
        await act(async () => {
            await checkPattern(screen.getByTestId('tabs'), 'tabs');
        });
    });
});
