import { describe, expect, it } from 'vitest';
import {
    chosenSummary,
    dateRange,
    EMPTY_OPTION,
    inDropdown,
    indicatorOf,
    joinEnd,
    presetRange,
    searchesOptions,
    selectOptions,
    splitEnd,
    todayIn,
    toDateRange,
    toList,
} from './filters';
import type { MessageKey } from './i18n';
import type { Filter } from './schema.gen';

const t = (key: MessageKey, replacements: Record<string, string | number> = {}) =>
    `${key}${Object.entries(replacements)
        .map(([name, value]) => ` ${name}=${value}`)
        .join('')}`;

const stage: Filter = {
    component: 'SelectFilter',
    name: 'stage',
    label: 'Stage',
    multiple: true,
    options: { pitch: 'Pitch', ready: 'Ready' },
};

describe('filters', () => {
    it('show in a dropdown when the layout says so, or past three without one', () => {
        expect(inDropdown([stage], 'dropdown')).toBe(true);
        expect(inDropdown([stage, stage, stage, stage], 'aboveContent')).toBe(false);
        expect(inDropdown([stage, stage, stage], null)).toBe(false);
        expect(inDropdown([stage, stage, stage, stage], undefined)).toBe(true);
    });

    it('list a select filter’s options after its empty choice', () => {
        expect(selectOptions({ ...stage, emptyOption: true }, t)).toEqual([
            { value: EMPTY_OPTION, label: 'table.filters.none' },
            { value: 'pitch', label: 'Pitch' },
            { value: 'ready', label: 'Ready' },
        ]);
        expect(toList(undefined)).toEqual([]);
        expect(toList('a')).toEqual(['a']);
    });

    it('search their options above seven, or when they search the server', () => {
        const eight = Array.from({ length: 8 }, (_, index) => ({ value: `${index}`, label: `${index}` }));
        expect(searchesOptions(stage, eight.slice(0, 7))).toBe(false);
        expect(searchesOptions(stage, eight)).toBe(true);
        expect(searchesOptions({ ...stage, searchable: true }, [])).toBe(true);
        const { options: _, ...withoutOptions } = stage;
        expect(searchesOptions({ ...withoutOptions, relationship: 'user' }, [])).toBe(true);
    });

    it('sum up their chosen values: one by its label, several by their count', () => {
        const labels = { pitch: 'Pitch', ready: 'Ready' };
        expect(chosenSummary(stage, undefined, labels, t)).toBe('table.filters.all');
        expect(chosenSummary({ ...stage, placeholder: 'Any stage' }, [], labels, t)).toBe('Any stage');
        expect(chosenSummary(stage, ['pitch'], labels, t)).toBe('Pitch');
        expect(chosenSummary(stage, ['pitch', 'ready'], labels, t)).toBe('table.filters.selected count=2');
    });

    it('read and write a date range with open ends and times', () => {
        expect(dateRange('2026-01-01..')).toEqual(['2026-01-01', '']);
        expect(dateRange(undefined)).toEqual(['', '']);
        expect(toDateRange('', '')).toBeUndefined();
        expect(toDateRange('2026-01-01T09:00', '2026-01-02')).toBe('2026-01-01T09:00..2026-01-02');
        expect(splitEnd('2026-01-01T09:00')).toEqual({ date: '2026-01-01', time: '09:00' });
        expect(splitEnd('')).toEqual({ date: null, time: null });
        expect(joinEnd('2026-01-01', '09:00:00')).toBe('2026-01-01T09:00');
        expect(joinEnd('2026-01-01', null)).toBe('2026-01-01');
        expect(joinEnd(null, '09:00')).toBe('');
    });

    it('compute the presets from today in the panel’s zone', () => {
        const now = new Date('2026-03-01T20:00:00Z');
        expect(todayIn('UTC', now)).toBe('2026-03-01');
        expect(todayIn('Asia/Ho_Chi_Minh', now)).toBe('2026-03-02');
        expect(presetRange('today', '2026-03-01')).toEqual(['2026-03-01', '2026-03-01']);
        expect(presetRange('yesterday', '2026-03-01')).toEqual(['2026-02-28', '2026-02-28']);
        expect(presetRange('last_7_days', '2026-03-01')).toEqual(['2026-02-23', '2026-03-01']);
        expect(presetRange('last_30_days', '2026-03-01')).toEqual(['2026-01-31', '2026-03-01']);
        expect(presetRange('this_month', '2026-03-15')).toEqual(['2026-03-01', '2026-03-15']);
        expect(presetRange('last_month', '2026-01-15')).toEqual(['2025-12-01', '2025-12-31']);
        expect(presetRange('this_year', '2026-03-15')).toEqual(['2026-01-01', '2026-03-15']);
    });

    it('say what each chip keeps', () => {
        const received: Filter = { component: 'DateFilter', name: 'created_at', label: 'Received' };
        expect(indicatorOf(received, '2026-01-01T09:00..2026-01-02', {}, t)).toBe(
            'table.filters.date.range_indicator label=Received from=2026-01-01 09:00 until=2026-01-02',
        );
        expect(indicatorOf(received, '..2026-01-02', {}, t)).toBe(
            'table.filters.date.until_indicator label=Received until=2026-01-02',
        );
        expect(indicatorOf(stage, ['pitch', 'gone'], { pitch: 'Pitch' }, t)).toBe(
            'table.filters.indicator label=Stage value=Pitch, gone',
        );
    });
});
