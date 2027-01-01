import type { EntryAction, EntryStates } from '@halogenhq/core';
import type { PerSize } from '@halogenhq/core/grid';
import type { Snippet } from 'svelte';

// What the parts of an infolist share, which a section or a repeated item changes for what it holds.
export type InfolistContext = {
    values: Readonly<Record<string, unknown>>;
    urls: Readonly<Record<string, string>>;
    lazyEntries: Record<string, EntryStates>;
    columns: PerSize<number>;
    // Only a record's View page runs an entry's suffix action, and a section's record actions.
    suffixAction?: Snippet<[EntryAction]>;
    headerAction?: Snippet<[EntryAction]>;
    // Inside a card, a section is drawn flat rather than as a card of its own.
    nested?: boolean;
    // Of a repeated item, such as `comments.0.`, which starts the ids of its entries.
    idPrefix?: string;
    // What the record's page shows at the end of its main column.
    after?: Snippet;
};
