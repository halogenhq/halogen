// What each page of the trace may take. `shown` is the round trips, one after another, until its content has painted,
// `usable` those until that content takes input and `complete` those until the page stops asking; `requests` and `kB`
// are those that the server answers, with their headers. A repeat load has the files of the first in the browser's
// cache. A budget goes down with the work that lowers its count, and goes up only for a feature that is worth it.
export type Counts = { shown: number; usable: number; complete: number; requests: number; kB: number };

type Budgets = Record<'cold' | 'repeat', Partial<Counts>>;

// The Forge's Backups and Operations badges cost each page two channel authorizations, which P47 T47.6 takes back with
// one channel for a user's badges. Post edit also loads the record's entries and the textarea apart from its form.
// The Tags and Media library plugins' asset modules, `halogen-tags.js` and `media-library.js` with their stylesheets,
// load on every page, two requests each, until a plugin's module loads only on the pages that use it.
export const budgets = {
    Dashboard: {
        cold: { shown: 3, usable: 3, complete: 8, requests: 88, kB: 890 },
        repeat: { shown: 1, usable: 1, complete: 2, requests: 16, kB: 20 },
    },
    'Posts list': {
        cold: { shown: 3, usable: 3, complete: 7, requests: 73, kB: 900 },
        repeat: { shown: 1, usable: 1, complete: 2, requests: 14, kB: 24 },
    },
    'Post edit': {
        cold: { shown: 4, usable: 4, complete: 6, requests: 85, kB: 975 },
        repeat: { shown: 1, usable: 1, complete: 2, requests: 14, kB: 45 },
    },
} satisfies Record<string, Budgets>;

// What `Panel::ssr` promises of every page that the server renders: its content paints with the document, once the
// browser has the stylesheets. The other counts are a report.
export const ssrBudgets: Budgets = { cold: { shown: 2 }, repeat: { shown: 1 } };
