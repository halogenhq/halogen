// @vitest-environment jsdom
import type { Component, EntryComponent } from '@halogenhq/core';
import { cleanup, render } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { EntryView } from '@/components/entries/entry';
afterEach(cleanup);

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
        const rendered: Component[] = [];
        render(
            <EntryView
                component={talks}
                value={[{ values: { minutes: 45 }, urls: {} }]}
                renderSchema={(children) => {
                    rendered.push(...children);
                    return null;
                }}
            />,
        );
        expect(rendered).toMatchObject([{ name: 'minutes', hiddenLabel: true, alignment: 'end' }]);
    });
});
