/** @module @internal */

// `@halogenhq/core/action-items`: how the actions of a page and of its records show, and what each run of theirs takes.
export {
    type PrimaryChoice,
    type RowSlots,
    dangerOnly,
    groupKey,
    hasShownAction,
    headerSlots,
    linkedOnNone,
    menusOf,
    rowSlots,
} from './action-slots';
export { actionLabel, modalText, recordHeading } from './action-words';
export {
    type RecordRun,
    type RecordRunOptions,
    type RunResource,
    type SelectedRecords,
    managerHeaderRun,
    onRecord,
    pageRecord,
    recordActionRun,
} from './record-run';
export { actionButtonLook } from './action-button';
export { type TriggerLook, LABELED_FROM, alignmentOf, menuPlacement, quietItem, triggerLook } from './action-look';
export { type ActionRun, actionKeyBinding, focusedRow, headerKeyBindings } from './action-key-binding';
