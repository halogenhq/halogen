// What each page of the trace may take. `usable` is the round trips, one after another, until its content shows and
// `complete` those until it stops asking; `requests` and `kB` are those that the server answers, with their headers.
// A repeat load has the files of the first in the browser's cache. A budget goes down with the work that lowers its
// count, and goes up only for a feature that is worth it.
export type Counts = { usable: number; complete: number; requests: number; kB: number };

export const budgets = {
    Dashboard: {
        cold: { usable: 3, complete: 8, requests: 81, kB: 890 },
        repeat: { usable: 1, complete: 2, requests: 15, kB: 20 },
    },
    'Posts list': {
        cold: { usable: 3, complete: 7, requests: 69, kB: 900 },
        repeat: { usable: 1, complete: 2, requests: 14, kB: 24 },
    },
    'Post edit': {
        cold: { usable: 4, complete: 6, requests: 77, kB: 970 },
        repeat: { usable: 1, complete: 2, requests: 14, kB: 45 },
    },
} satisfies Record<string, Record<'cold' | 'repeat', Counts>>;
