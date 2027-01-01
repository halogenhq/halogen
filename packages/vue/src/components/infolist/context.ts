import type { EntryAction, EntryStates } from '@halogenhq/core';
import type { PerSize } from '@halogenhq/core/grid';
import type { FunctionalComponent } from 'vue';

type RecordActionSlot = (scope: EntryAction) => unknown;

// What the parts of an infolist share, which a section or a repeated item changes for what it holds.
export type InfolistContext = {
    values: Readonly<Record<string, unknown>>;
    urls: Readonly<Record<string, string>>;
    lazyEntries: Record<string, EntryStates>;
    columns: PerSize<number>;
    // Only a record's View page runs an entry's suffix action, and a section's record actions.
    suffixAction?: RecordActionSlot;
    headerAction?: RecordActionSlot;
    // Inside a card, a section is drawn flat rather than as a card of its own.
    nested?: boolean;
    // Of a repeated item, such as `comments.0.`, which starts the ids of its entries.
    idPrefix?: string;
    // What the record's page shows at the end of its main column.
    after?: () => unknown;
};

// Draws a slot that the context carries down.
export const ContextSlot: FunctionalComponent<{ draw: (scope?: any) => unknown; scope?: object }> = ({ draw, scope }) =>
    draw(scope) as ReturnType<FunctionalComponent>;
ContextSlot.props = ['draw', 'scope'];
