import { firstDayOfWeek } from '@ui-sdk/core/date';
import { describe, expect, it } from 'vitest';
import vectors from '../../../conformance/vectors/date-ranges.json';
import { DATE_RANGES, dateRange, joinEnd, namedRange, splitEnd, todayIn, toDateRange } from './date-filter';

describe('a date filter', () => {
    it('read and write a date range with open ends and times', () => {
        expect(dateRange('2026-01-01..', '2026-03-01', 1)).toEqual(['2026-01-01', '']);
        expect(dateRange(undefined, '2026-03-01', 1)).toEqual(['', '']);
        expect(toDateRange('', '')).toBeUndefined();
        expect(toDateRange('2026-01-01T09:00', '2026-01-02')).toBe('2026-01-01T09:00..2026-01-02');
        expect(splitEnd('2026-01-01T09:00')).toEqual({ date: '2026-01-01', time: '09:00' });
        expect(splitEnd('')).toEqual({ date: null, time: null });
        expect(joinEnd('2026-01-01', '09:00:00')).toBe('2026-01-01T09:00');
        expect(joinEnd('2026-01-01', null)).toBe('2026-01-01');
        expect(joinEnd(null, '09:00')).toBe('');
    });

    it('knows today in the panel’s zone', () => {
        const now = new Date('2026-03-01T20:00:00Z');
        expect(todayIn('UTC', now)).toBe('2026-03-01');
        expect(todayIn('Asia/Ho_Chi_Minh', now)).toBe('2026-03-02');
    });

    it.each(vectors.cases)(
        'gives the days of $range at $now in $timezone and $locale',
        ({ now, timezone, locale, range, from, until }) => {
            const today = todayIn(timezone, new Date(now));
            expect(dateRange(range, today, firstDayOfWeek(locale))).toEqual([from ?? '', until ?? '']);
        },
    );

    it('lists the ranges that the vectors name', () => {
        expect(DATE_RANGES).toEqual([...new Set(vectors.cases.map(({ range }) => range))]);
        expect(namedRange('last_7_days')).toBe('last_7_days');
        expect(namedRange('2026-01-01..')).toBeNull();
        expect(namedRange('tomorrow')).toBeNull();
    });
});
