// What each page of the trace may take. `shown` is the round trips, one after another, until its content has painted,
// `usable` those until that content takes input and `complete` those until the page stops asking; `requests` and `kB`
// are those that the server answers, with their headers. A repeat load has the files of the first in the browser's
// cache. A budget goes down with the work that lowers its count, and goes up only for a feature that is worth it.
export type Counts = { shown: number; usable: number; complete: number; requests: number; kB: number };

type Budgets = Record<'cold' | 'repeat', Partial<Counts>>;

// Post edit loads the record's entries and the textarea apart from its form. The dashboard and the posts list load
// Chart.js apart from their charts, whose legend and table don't wait for it.
export const budgets = {
    Dashboard: {
        cold: { shown: 3, usable: 3, complete: 8, requests: 83, kB: 835 },
        repeat: { shown: 1, usable: 1, complete: 2, requests: 15, kB: 20 },
    },
    'Posts list': {
        cold: { shown: 3, usable: 3, complete: 7, requests: 67, kB: 845 },
        repeat: { shown: 1, usable: 1, complete: 2, requests: 12, kB: 24 },
    },
    'Post edit': {
        cold: { shown: 4, usable: 4, complete: 6, requests: 79, kB: 970 },
        repeat: { shown: 1, usable: 1, complete: 2, requests: 12, kB: 45 },
    },
} satisfies Record<string, Budgets>;

// What `Panel::ssr` promises of every page that the server renders: its content paints with the document, once the
// browser has the stylesheets. The other counts are a report.
export const ssrBudgets: Budgets = { cold: { shown: 2 }, repeat: { shown: 1 } };
