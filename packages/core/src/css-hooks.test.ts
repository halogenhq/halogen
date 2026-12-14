import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { CHART_LABELS_HOOK, CSS_HOOKS, HOOK_STATE, type CssHook } from './css-hooks';

const page = readFileSync(new URL('../../../docs/shared/css-hooks.md', import.meta.url), 'utf8');

/** The words in backticks of a cell of the reference page's tables. */
const words = (cell = '') => [...cell.matchAll(/`([^`]+)`/g)].map(([, word]) => word);

/** Each row of the reference page's tables: the hook, the value its part takes, and its part's states. */
const rows = page
    .split('\n')
    .filter((line) => line.startsWith('| `data-halogen-'))
    .map((line) => {
        const [hook, , value, states] = line
            .split('|')
            .slice(1, -1)
            .map((cell) => cell.trim());
        return { hook: words(hook)[0], value, states: words(states) };
    });

const hookOf = (name: string): CssHook => CSS_HOOKS[name as keyof typeof CSS_HOOKS];

describe('the frozen CSS hooks', () => {
    it('are those that the reference page lists, the chart labels among them and the state apart', () => {
        expect(rows.length).toBeGreaterThan(0);
        expect(Object.keys(CSS_HOOKS).sort()).toEqual(rows.map(({ hook }) => hook).sort());
        expect(Object.keys(CSS_HOOKS)).toContain(CHART_LABELS_HOOK);
        expect(Object.keys(CSS_HOOKS)).not.toContain(HOOK_STATE);
    });

    it('mark by their presence the parts whose value the page leaves empty, and take its words elsewhere', () => {
        for (const { hook, value } of rows) {
            const { values } = hookOf(hook);
            if (value === 'Empty') expect(values, hook).toBeUndefined();
            else expect(values, hook).toBeDefined();
            if (Array.isArray(values)) expect([...values].sort(), hook).toEqual(words(value).sort());
        }
    });

    it('give each part the states that the page lists for it', () => {
        for (const { hook, states } of rows) expect([...(hookOf(hook).states ?? [])], hook).toEqual(states);
    });
});
