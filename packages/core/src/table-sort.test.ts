import { describe, expect, it } from 'vitest';
import translations from '../lang/en.json';
import { wordsOf } from '../test/words';
import {
    defaultLevels,
    headingsSort,
    levelParam,
    MAX_SORT_LEVELS,
    sortChoices,
    sortLevels,
    sortParam,
} from './table-sort';

const t = wordsOf(translations);

describe('table sort', () => {
    it('writes each level in turn, a descending one after a dash', () => {
        expect(levelParam({ name: 'stage', descending: false })).toBe('stage');
        expect(levelParam({ name: 'stage', descending: true })).toBe('-stage');
        expect(
            sortParam([
                { name: 'published_at', descending: true },
                { name: 'title', descending: false },
            ]),
        ).toBe('-published_at,title');
    });

    it('writes no sort without a level, and no more levels than the server keeps', () => {
        expect(sortParam([])).toBeUndefined();
        const levels = Array.from({ length: MAX_SORT_LEVELS + 2 }, (_, index) => ({
            name: `c${index}`,
            descending: false,
        }));
        expect(sortParam(levels)?.split(',')).toHaveLength(MAX_SORT_LEVELS);
    });

    it('leaves the order to the headings where they stay in view and give the default back', () => {
        const [title, hidden] = [
            { name: 'title', sortable: true },
            { name: 'views', sortable: true, visibleFrom: 'xl' as const },
        ];
        const by = (column: string) => ({ column, descending: true });
        expect(headingsSort({}, [title])).toBe(true);
        expect(headingsSort({ defaultSort: by('title') }, [title])).toBe(true);
        expect(headingsSort({ defaultSort: by('created_at') }, [title])).toBe(false);
        expect(headingsSort({ defaultSort: by('title'), defaultSortThen: [by('id')] }, [title])).toBe(false);
        expect(headingsSort({}, [title, hidden])).toBe(false);
    });

    it('reads the levels back from what it writes', () => {
        const levels = [
            { name: 'published_at', descending: true },
            { name: 'title', descending: false },
        ];
        expect(sortLevels(sortParam(levels))).toEqual(levels);
        expect(sortLevels(undefined)).toEqual([]);
    });

    describe('the "Sort by" select', () => {
        const columns = [
            { name: 'title', label: 'Title', sortable: true },
            { name: 'stage', label: 'Stage', sortable: true },
            { name: 'slug', label: 'Slug', sortable: false },
        ];
        const stage = { name: 'stage', descending: false };
        const published = { name: 'published_at', descending: true };

        it('offers the default order and each sortable column both ways', () => {
            const { choices } = sortChoices(columns, [], [], t);
            expect(choices.map((choice) => choice.label)).toEqual([
                'Default order',
                'Title, ascending',
                'Title, descending',
                'Stage, ascending',
                'Stage, descending',
            ]);
        });

        // B5: a list sorted by its default of two levels showed a blank select, whose value matched no choice.
        it('shows the default order for a sort that is the table’s default, of one level or several', () => {
            const defaults = defaultLevels({
                defaultSort: { column: 'stage', descending: false },
                defaultSortThen: [{ column: 'published_at', descending: true }],
            });
            expect(defaults).toEqual([stage, published]);
            const { choices, value } = sortChoices(columns, [stage, published], defaults, t);
            expect(value).toBe('');
            // A default order by a column that the list hides is named when the table's columns come along.
            const label = (options: { choices: { value: string; label: string }[] }) =>
                options.choices.find((choice) => choice.value === '')?.label;
            expect(label({ choices })).toBe('Default order');
            const all = [...columns, { name: 'published_at', label: 'Published at', sortable: true }];
            expect(label(sortChoices(columns, [], defaults, t, all))).toBe('Default (Stage, then Published at)');
        });

        it('shows a sort of one sortable column as that column’s choice', () => {
            expect(sortChoices(columns, [{ name: 'title', descending: true }], [stage], t).value).toBe('-title');
        });

        it('names any other sort in turn, as a choice of its own', () => {
            const { choices, value } = sortChoices(columns, [{ name: 'title', descending: false }, stage], [], t);
            expect(value).toBe('title,stage');
            expect(choices.at(-1)).toEqual({ value: 'title,stage', label: 'Title, ascending, then Stage, ascending' });
        });
    });
});
