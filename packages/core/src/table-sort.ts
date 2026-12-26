import type { Translator } from './i18n';
import type { Column, DefaultSort, SortLevel } from './contract.gen';

// The server keeps no more levels of a sort.
export const MAX_SORT_LEVELS = 5;

// A `-` before the name runs from the highest value down.
export function levelParam(level: SortLevel): string {
    return `${level.descending ? '-' : ''}${level.name}`;
}

// Such as `-published_at,title`.
export function sortParam(levels: SortLevel[]): string | undefined {
    return levels.length ? levels.slice(0, MAX_SORT_LEVELS).map(levelParam).join(',') : undefined;
}

// For a table sorted in the browser.
export function sortLevels(param: string | undefined): SortLevel[] {
    return (param ?? '')
        .split(',')
        .filter(Boolean)
        .slice(0, MAX_SORT_LEVELS)
        .map((level) =>
            level.startsWith('-') ? { name: level.slice(1), descending: true } : { name: level, descending: false },
        );
}

export function defaultLevels(table: {
    defaultSort?: DefaultSort | null;
    defaultSortThen?: DefaultSort[];
}): SortLevel[] {
    return [...(table.defaultSort ? [table.defaultSort] : []), ...(table.defaultSortThen ?? [])].map((level) => ({
        name: level.column,
        descending: level.descending,
    }));
}

// Whether the headings give every order that Display does: each stays in view, and a click gives the default back, which
// a table with a default sort never leaves by a third one.
export function headingsSort(
    table: { defaultSort?: DefaultSort | null; defaultSortThen?: DefaultSort[] },
    columns: Pick<Column, 'name' | 'sortable' | 'visibleFrom'>[],
): boolean {
    const sortable = columns.filter((column) => column.sortable);
    const [first, ...then] = defaultLevels(table);
    return (
        sortable.every((column) => !column.visibleFrom) &&
        (!first || (then.length === 0 && sortable.some(({ name }) => name === first.name)))
    );
}

// `value` is `''` for the default order.
export type SortChoice = { value: string; label: string };

// The select always shows the sort: one that no sortable column's choice gives, such as the several levels of a
// shift-click on the headers or of a saved view, is a choice of its own that names its levels in turn.
export function sortChoices(
    columns: Pick<Column, 'name' | 'label' | 'sortable'>[],
    sort: SortLevel[],
    defaults: SortLevel[],
    t: Translator,
    // Every column of the table, since the viewer may hide one that sorts the list.
    named: Pick<Column, 'name' | 'label'>[] = columns,
): { choices: SortChoice[]; value: string } {
    const labels = new Map(named.map((column) => [column.name, column.label]));
    const levelLabel = (level: SortLevel) =>
        t(level.descending ? 'table.sort.descending' : 'table.sort.ascending', {
            label: labels.get(level.name) ?? level.name,
        });
    const then = (first: string, next: string) => t('table.sort.then', { first, next });
    // An order by what no column shows stays unnamed.
    const isNamed = defaults.length > 0 && defaults.every((level) => labels.has(level.name));
    const choices: SortChoice[] = [
        {
            value: '',
            label: isNamed
                ? t('table.sort.default_of', { order: defaults.map((level) => labels.get(level.name)!).reduce(then) })
                : t('table.sort.default'),
        },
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
    const label = sort.map(levelLabel).reduce(then);
    return { choices: [...choices, { value: current, label }], value: current };
}
