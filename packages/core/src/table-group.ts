import { formatDate } from './format';
import type { Translator } from './i18n';
import type { RecordGroup, SortLevel, Table, TableGroup } from './contract.gen';
import { levelParam } from './table-sort';

/** A run of a page's rows under their group, or under none when the page isn't grouped. */
export type GroupedRows<T> = { group: RecordGroup | null; rows: T[] };

/**
 * The list's group as `group=` writes it: the group, after a `-` from the highest value down; an empty value, which
 * turns a default group off, when the user groups by nothing; or none to leave the table's default.
 */
export function groupParam(table: Table, group: SortLevel | null): string | undefined {
    if (group) return levelParam(group);
    return table.defaultGroup ? '' : undefined;
}

/**
 * The page's rows in the runs that the server's `groups` mark, in order, each under its group. Rows that no group
 * covers, as on a page that isn't grouped, run under none.
 */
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

/**
 * The groups of the pages that a list scrolling infinitely shows one after another, whose `groups` hold each page's
 * groups in turn, each starting from its page's first record: the same groups, starting where their records sit among
 * every page's, with a group that runs on from one page into the next joined into one. A joined group has no
 * summaries, which each page sums up alone.
 */
export function joinGroups(groups: RecordGroup[] | null | undefined): RecordGroup[] | null {
    if (!groups) return null;
    const joined: RecordGroup[] = [];
    let start = 0;
    for (const group of groups) {
        const last = joined.at(-1);
        if (last && last.key === group.key && last.start + last.count === start) {
            joined[joined.length - 1] = {
                key: last.key,
                title: last.title,
                start: last.start,
                count: last.count + group.count,
            };
        } else {
            joined.push({ ...group, start });
        }
        start += group.count;
    }
    return joined;
}

/** What tells a group apart from the page's others, the records without a value among them. */
export function groupId(group: RecordGroup): string {
    return JSON.stringify(group.key);
}

/**
 * What a group's row says: its title, a day of a date group in `locale`, the page's formatting locale, or the
 * catalog's word for the records without a value.
 */
export function groupTitle(group: RecordGroup, spec: TableGroup | undefined, t: Translator, locale: string): string {
    if (group.title === null) return t('table.group.blank');
    if (!spec?.date) return group.title;
    return formatDate('date', group.title, { locale, dateStyle: 'full' })?.text ?? group.title;
}
