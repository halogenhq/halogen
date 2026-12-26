import type {
    Action,
    FileDetailsByPath,
    FileUrls,
    Form,
    OptionLabels,
    RecordView,
    Resource,
    ResourceRecord,
} from '@halogenhq/core';

export type ManagerFormProps = {
    // The manager's or the simple resource's.
    resource: Resource;
    // The modal's records and its relationship selects' searches are under it.
    managerUrl: string;
    // None to create one.
    record?: ResourceRecord;
    optionLabels?: OptionLabels;
    // Of the record's files. A create has none.
    fileUrls?: FileUrls;
    downloadUrls?: FileUrls;
    fileDetails?: FileDetailsByPath;
    // The table's, which a save reloads alone.
    only: string[];
    readOnly?: boolean;
    // The edit modal of a locked record shows it in place of the manager's form: every field read-only, under the
    // reason.
    lockedForm?: Form;
    // `loading` shows the form's place until its record arrives, and `failed` closes the modal.
    status?: 'loading' | 'failed';
};

export type ManagerModalProps = ManagerFormProps & {
    // Create or a row's Edit or View, whose slide-over and width the modal takes.
    action?: Action;
    // The related record as its View page shows it, in place of the form.
    view?: RecordView;
    // Where the focus returns, or `null` for UI SDK's own return.
    finalFocus?: () => HTMLElement | null;
    // Once the modal's closing animation has ended.
    onClosed: () => void;
};
