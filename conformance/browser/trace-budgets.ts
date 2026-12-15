// What each page of the trace may take. `usable` is the round trips, one after another, until its content shows and
// `complete` those until it stops asking; `requests` and `kB` are those that the server answers, with their headers.
// A repeat load has the files of the first in the browser's cache. A budget goes down with the work that lowers its
// count, and goes up only for a feature that is worth it.
import type { Backend } from './backend';

export type Counts = { usable: number; complete: number; requests: number; kB: number };

type Budget = Omit<Counts, 'kB'> & { kB: Record<Backend, number> };

export const budgets = {
    Dashboard: {
        cold: { usable: 3, complete: 10, requests: 220, kB: { rust: 1_330, go: 1_430 } },
        repeat: { usable: 1, complete: 6, requests: 19, kB: { rust: 40, go: 120 } },
    },
    'Posts list': {
        cold: { usable: 3, complete: 10, requests: 202, kB: { rust: 1_300, go: 1_420 } },
        repeat: { usable: 1, complete: 7, requests: 15, kB: { rust: 45, go: 135 } },
    },
    'Post edit': {
        cold: { usable: 4, complete: 11, requests: 276, kB: { rust: 1_460, go: 1_575 } },
        repeat: { usable: 1, complete: 8, requests: 18, kB: { rust: 70, go: 150 } },
    },
} satisfies Record<string, Record<'cold' | 'repeat', Budget>>;
