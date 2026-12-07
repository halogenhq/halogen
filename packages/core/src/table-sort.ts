import type { SortLevel } from './schema.gen';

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
