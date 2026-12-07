import { describe, expect, it } from 'vitest';
import { joinEnd, presetRange, splitEnd, todayIn, toDateRange } from './date-filter';
import { dateRange } from './filters';

describe('a date filter', () => {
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
});
