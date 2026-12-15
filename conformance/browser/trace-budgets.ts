// What each page of the trace may take. `usable` is the round trips, one after another, until its content shows and
// `complete` those until it stops asking; `requests` and `kB` are those that the server answers, with their headers.
// A repeat load has the files of the first in the browser's cache. A budget goes down with the work that lowers its
// count, and goes up only for a feature that is worth it.
import type { Backend } from './backend';

export type Counts = { usable: number; complete: number; requests: number; kB: number };

type Budget = Omit<Counts, 'kB'> & { kB: Record<Backend, number> };

export const budgets = {
    Dashboard: {
        cold: { usable: 3, complete: 8, requests: 55, kB: { rust: 1_090, go: 1_160 } },
        repeat: { usable: 1, complete: 5, requests: 19, kB: { rust: 28, go: 100 } },
    },
    'Posts list': {
        cold: { usable: 3, complete: 10, requests: 42, kB: { rust: 1_095, go: 1_180 } },
        repeat: { usable: 1, complete: 6, requests: 15, kB: { rust: 28, go: 115 } },
    },
    'Post edit': {
        cold: { usable: 4, complete: 10, requests: 52, kB: { rust: 1_165, go: 1_240 } },
        repeat: { usable: 1, complete: 7, requests: 18, kB: { rust: 51, go: 130 } },
    },
} satisfies Record<string, Record<'cold' | 'repeat', Budget>>;
