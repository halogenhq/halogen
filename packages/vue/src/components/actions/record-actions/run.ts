import type { ActionItem, ActionView, RecordActionState, Resource, ResourceRecord } from '@halogenhq/core';
import type { RowSlots, SelectedRecords } from '@halogenhq/core/action-items';
import type { Selection } from '@halogenhq/core/table';
import type { HTMLAttributes } from 'vue';
import type { RunnerState } from '@/components/actions/action-runner';

export interface RecordRunProps {
    // Such as the table's `recordActions`.
    items: ActionItem[];
    // By the action's name. The record doesn't show an action without a state.
    states: Record<string, RecordActionState>;
    resource: Resource;
    record: ResourceRecord;
    // The record's actions run under it.
    recordUrl: string;
    // The query of the list that its pages lead through, which their links carry.
    list?: string;
    // The actions that run on no record, such as a page header's, run under it.
    resourceUrl?: string;
    runner: RunnerState;
    // For an action that reads the table's selection.
    selected?: SelectedRecords;
    // The list's, which a record that its own action removes leaves.
    selection?: Pick<Selection, 'drop'>;
    // The page prop of a table that another page embeds, such as a relation manager's `relationManager:comments`, whose
    // row shows an optimistic action's outcome. A list's rows are the page's own `records`.
    tableProp?: string;
}

export interface RecordActionsProps extends RecordRunProps {
    // For an action that doesn't say its own.
    view: ActionView;
    // Such as `flex-wrap` in a page's header.
    class?: HTMLAttributes['class'];
    // A place that is a line of text, as an entry's suffix or a record's card, keeps the triggers that high.
    inline?: boolean;
}

export interface RowActionsProps extends RecordActionsProps {
    slots: RowSlots;
    // The slots that any row of the page fills, which every row keeps room for, so that they line up.
    reserved: { primary: boolean; menu: boolean };
    // One slot alone, for a card that holds them apart, where nothing lines up and an empty one keeps no room.
    only?: 'primary' | 'menu';
}
