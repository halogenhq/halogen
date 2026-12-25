import type { ActionView } from '@halogenhq/core';
import type { RecordRunOptions, RowSlots } from '@halogenhq/core/action-items';

export type RecordActionsProps = RecordRunOptions & {
    // For an action that doesn't say its own.
    view: ActionView;
    // Such as `flex-wrap` in a page's header.
    class?: string;
    // A place that is a line of text, as an entry's suffix or a record's card, keeps the triggers that high.
    inline?: boolean;
};

export type RowActionsProps = Omit<RecordActionsProps, 'class'> & {
    slots: RowSlots;
    // The slots that any row of the page fills, which every row keeps room for, so that they line up.
    reserved: { primary: boolean; menu: boolean };
    // One slot alone, for a card that holds them apart, where nothing lines up and an empty one keeps no room.
    only?: 'primary' | 'menu';
};
