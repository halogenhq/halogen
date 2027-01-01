import { formatDate } from './formatted-date';
import type { Translator } from './i18n';
import type { RecordGroup, SortLevel, Table, TableGroup } from './contract.gen';
import { levelParam } from './table-sort';

// `group` is `null` when the page isn't grouped.
export type GroupedRows<T> = { group: RecordGroup | null; rows: T[] };

// An empty value turns a default group off, and `undefined` leaves the table's default.
export function groupParam(table: Table, group: SortLevel | null): string | undefined {
    if (group) return levelParam(group);
    return table.defaultGroup ? '' : undefined;
}

// Rows that no group covers run under none.
export function groupRows<T>(rows: T[], groups: RecordGroup[] | null | undefined): GroupedRows<T>[] {
    if (!groups?.length) return rows.length ? [{ group: null, rows }] : [];
    const runs: GroupedRows<T>[] = [];
    let next = 0;
    for (const group of [...groups].sort((a, b) => a.start - b.start)) {
        const start = Math.max(group.start, next);
        if (start > next) runs.push({ group: null, rows: rows.slice(next, start) });
        const end = Math.min(group.start + group.count, rows.length);
        if (end > start) runs.push({ group, rows: rows.slice(start, end) });
        next = Math.max(next, end);
    }
    if (next < rows.length) runs.push({ group: null, rows: rows.slice(next) });
    return runs;
}

// The groups of a list that scrolls infinitely, whose `groups` hold each page's in turn, each starting from its page's
// first record. A group that runs on from one page into the next is joined into one, and keeps its summaries, which
// cover its records on every page.
export function joinGroups(groups: RecordGroup[] | null | undefined): RecordGroup[] | null {
    if (!groups) return null;
    const joined: RecordGroup[] = [];
    let start = 0;
    for (const group of groups) {
        const last = joined.at(-1);
        if (last && last.key === group.key && last.start + last.count === start) {
            joined[joined.length - 1] = { ...last, count: last.count + group.count };
        } else {
            joined.push({ ...group, start });
        }
        start += group.count;
    }
    return joined;
}

// Tells the group of the records without a value apart too.
export function groupId(group: RecordGroup): string {
    return JSON.stringify(group.key);
}

export function groupTitle(group: RecordGroup, spec: TableGroup | undefined, t: Translator, locale: string): string {
    if (group.title === null) return t('table.group.blank');
    if (!spec?.date) return group.title;
    return formatDate(group.title, { format: 'date', locale, dateStyle: 'full' })?.text ?? group.title;
}

// The heading of a group's rows under the list's own.
const LEVELS = ['h2', 'h3', 'h4', 'h5', 'h6'] as const;

export type HeadingLevel = (typeof LEVELS)[number];

export function levelUnder(level: HeadingLevel): HeadingLevel {
    return LEVELS[LEVELS.indexOf(level) + 1] ?? 'h6';
}
