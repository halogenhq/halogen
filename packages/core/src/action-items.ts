// `@halogenhq/core/action-items`: how the actions of a page and of its records show, and what each run of theirs takes.
export {
    type HeaderSlots,
    type PrimaryChoice,
    type RowSlots,
    dangerOnly,
    groupKey,
    hasShownAction,
    headerSlots,
    isDestructive,
    linkedOnNone,
    rowSlots,
} from './action-slots';
export { actionLabel, modalText, recordHeading } from './action-words';
export { type RecordRun, type RecordRunOptions, type SelectedRecords, onRecord, recordActionRun } from './record-run';
