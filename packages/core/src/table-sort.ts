import type { Translator } from './i18n';
import type { Column, DefaultSort, SortLevel } from './contract.gen';

/** The most levels that a list sorts by, as the server keeps them (`halogen::table::MAX_SORT_LEVELS`). */
export const MAX_SORT_LEVELS = 5;

/** A level of a sort or a group as the query string writes it: its name, after a `-` when it runs from the highest value down. */
export function levelParam(level: SortLevel): string {
    return `${level.descending ? '-' : ''}${level.name}`;
}

/** The levels of a sort as `sort=` writes them, in turn, as `-published_at,title`, or none for no level. */
export function sortParam(levels: SortLevel[]): string | undefined {
    return levels.length ? levels.slice(0, MAX_SORT_LEVELS).map(levelParam).join(',') : undefined;
}

/** The levels of a sort that `sort=` writes, the reverse of `sortParam`, as a table sorted in the browser keeps them. */
export function sortLevels(param: string | undefined): SortLevel[] {
    return (param ?? '')
        .split(',')
        .filter(Boolean)
        .slice(0, MAX_SORT_LEVELS)
        .map((level) =>
            level.startsWith('-') ? { name: level.slice(1), descending: true } : { name: level, descending: false },
        );
}

/** The levels of a table's default sort, in turn, as its schema's `defaultSort` and `defaultSortThen` give them. */
export function defaultLevels(table: {
    defaultSort?: DefaultSort | null;
    defaultSortThen?: DefaultSort[];
}): SortLevel[] {
    return [...(table.defaultSort ? [table.defaultSort] : []), ...(table.defaultSortThen ?? [])].map((level) => ({
        name: level.column,
        descending: level.descending,
    }));
}

/** A choice of a list's "Sort by" select: its sort as the query string writes it, `''` for the default order. */
export type SortChoice = { value: string; label: string };

/**
 * The choices of a list's "Sort by" select, and the one that shows the list's sort, `sort`: the default order, then
 * each sortable column of `columns` ascending and descending. The select always shows the sort: a sort by one sortable
 * column is that column's choice, the table's `defaults` (or no sort) is the default order, and any other sort, such
 * as one of several levels that a shift-click on the headers or a saved view gave, is a choice of its own that names
 * its levels in turn.
 */
export function sortChoices(
    columns: Pick<Column, 'name' | 'label' | 'sortable'>[],
    sort: SortLevel[],
    defaults: SortLevel[],
    t: Translator,
): { choices: SortChoice[]; value: string } {
    const labels = new Map(columns.map((column) => [column.name, column.label]));
    const levelLabel = (level: SortLevel) =>
        t(level.descending ? 'table.sort.descending' : 'table.sort.ascending', {
            label: labels.get(level.name) ?? level.name,
        });
    const choices: SortChoice[] = [
        { value: '', label: t('table.sort.default') },
        ...columns
            .filter((column) => column.sortable)
            .flatMap((column) =>
                [false, true].map((descending) => {
                    const level = { name: column.name, descending };
                    return { value: levelParam(level), label: levelLabel(level) };
                }),
            ),
    ];
    const current = sortParam(sort) ?? '';
    if (choices.some((choice) => choice.value === current)) return { choices, value: current };
    if (current === (sortParam(defaults) ?? '')) return { choices, value: '' };
    const label = sort.map(levelLabel).reduce((first, next) => t('table.sort.then', { first, next }));
    return { choices: [...choices, { value: current, label }], value: current };
}
