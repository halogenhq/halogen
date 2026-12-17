import { router } from '@inertiajs/core';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { createAllSummaries, type AllSummariesOptions } from './all-summaries';
import type { ColumnSummaries, TableQuery } from './contract.gen';

type Reload = NonNullable<Parameters<typeof router.reload>[0]>;

const query: TableQuery = {
    search: null,
    searchColumns: {},
    sort: [],
    group: null,
    page: 1,
    cursor: null,
    perPage: 10,
    filters: {},
    tab: null,
};

const every: ColumnSummaries = { fee: { sum: 900 } };
const drafts: ColumnSummaries = { fee: { sum: 200 } };

const reload = vi.spyOn(router, 'reload');
const asked = () => reload.mock.lastCall![0] as Reload;
const remember = vi.spyOn(router, 'remember');
const restore = vi.spyOn(router, 'restore');

beforeEach(() => {
    reload.mockReset().mockImplementation(() => {});
    remember.mockReset().mockImplementation(() => {});
    restore.mockReset().mockReturnValue(undefined);
});
let stops: (() => void)[] = [];
afterEach(() => {
    stops.forEach((stop) => stop());
    stops = [];
});

type Given = { values?: ColumnSummaries | null; query?: TableQuery; clientSide?: boolean };

const options = ({ values, query: current = query, clientSide = false }: Given): AllSummariesOptions => ({
    values,
    query: current,
    clientSide,
});

// As the list's renders set it: `result.current` is what the footer shows of the last render.
function list(given: Given) {
    const session = createAllSummaries(options(given));
    let shown = options(given);
    const stop = session.start();
    stops.push(stop);
    return {
        result: {
            get current() {
                return session.shown(shown);
            },
        },
        rerender: (next: Given) => {
            shown = options(next);
            session.setOptions(shown);
        },
        unmount: stop,
    };
}

const filtered = { ...query, filters: { stage: 'draft' } };
const succeed = () => void asked().onSuccess?.({} as never);

describe('createAllSummaries', () => {
    it("waits for the page's own, and keeps them for another page, sort or group", () => {
        const { result, rerender } = list({});
        expect(result.current).toBeUndefined();
        rerender({ values: every });
        expect(result.current).toBe(every);
        rerender({ values: every, query: { ...query, page: 2, sort: [{ name: 'title', descending: true }] } });
        expect(result.current).toBe(every);
        expect(reload).not.toHaveBeenCalled();
    });

    it('asks for those of a filter after the rows, and shows none until they come', () => {
        const { result, rerender } = list({ values: every });
        rerender({ values: every, query: filtered });
        expect(result.current).toBeUndefined();
        expect(reload).toHaveBeenCalledTimes(1);
        expect(asked().only).toEqual(['allSummaries']);
        rerender({ values: drafts, query: filtered });
        succeed();
        expect(result.current).toBe(drafts);
        expect(reload).toHaveBeenCalledTimes(1);
    });

    it("drops its request for a search that another one follows, and not the page's own", () => {
        const { rerender } = list({});
        rerender({ query: { ...query, search: 'ru' } });
        expect(reload, "the first query's are still on their way").not.toHaveBeenCalled();
        rerender({ values: every, query: { ...query, search: 'ru' } });
        expect(reload).toHaveBeenCalledTimes(1);
        const cancel = vi.fn();
        asked().onCancelToken?.({ cancel });
        rerender({ values: every, query: { ...query, search: 'rust' } });
        expect(cancel).toHaveBeenCalledTimes(1);
        expect(reload).toHaveBeenCalledTimes(2);
    });

    it("shows the last ones while a write's visit brings the page without them", () => {
        const { result, rerender } = list({ values: every });
        rerender({});
        expect(result.current).toBe(every);
        expect(reload).not.toHaveBeenCalled();
    });

    it('asks again when the history gives back a page that left before they came', () => {
        const { rerender, unmount } = list({ values: every });
        rerender({ values: every, query: filtered });
        const [kept, key] = remember.mock.lastCall!;
        unmount();
        reload.mockClear();
        restore.mockImplementation((asked) => (asked === key ? kept : undefined) as never);
        const { result } = list({ values: every, query: filtered });
        expect(result.current).toBeUndefined();
        expect(reload).toHaveBeenCalledTimes(1);
    });

    it('asks for none of a table without any, nor for a search in the browser', () => {
        const none = list({ values: null });
        none.rerender({ values: null, query: filtered });
        expect(none.result.current).toBeNull();
        const inBrowser = list({ values: every, clientSide: true });
        inBrowser.rerender({ values: every, query: { ...query, search: 'rust' }, clientSide: true });
        expect(inBrowser.result.current).toBe(every);
        expect(reload).not.toHaveBeenCalled();
    });
});
