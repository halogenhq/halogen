// @vitest-environment jsdom
import type { TableTab } from '@halogenhq/core';
import { checkPattern } from '@ui-sdk/core/testing';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { DataTableTabs } from '@/components/data-table-tabs';

afterEach(cleanup);

const tabs = [
    { name: 'all', label: 'All' },
    { name: 'drafts', label: 'Drafts', badgeCount: true, badgeColor: 'warning' },
    { name: 'scheduled', label: 'Scheduled' },
] as TableTab[];

/** The list's tabs over the tab that the list's URL names, which opening another visits, beside the list. */
function Tabs({ onChange }: { onChange: (name: string) => void }) {
    const [value, setValue] = useState('all');
    return (
        <div data-testid="tabs">
            <DataTableTabs
                tabs={tabs}
                value={value}
                counts={{ drafts: 4 }}
                label="Posts"
                tabId={(name) => `tab-${name}`}
                panelId="panel"
                onChange={(name) => {
                    onChange(name);
                    setValue(name);
                }}
            />
            <div role="tabpanel" id="panel" aria-labelledby={`tab-${value}`}>
                <p>The {value} posts</p>
            </div>
        </div>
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
        expect(drafts.getAttribute('aria-controls')).toBe('panel');
        expect(screen.getByRole('tabpanel', { name: /^Drafts/ }).textContent).toBe('The drafts posts');
    });

    it("follows WAI-ARIA's tabs pattern, with the list as the panel its tabs control", async () => {
        render(<Tabs onChange={() => {}} />);
        await act(async () => {
            await checkPattern(screen.getByTestId('tabs'), 'tabs');
        });
    });
});
