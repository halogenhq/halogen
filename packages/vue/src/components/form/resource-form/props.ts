import type {
    FileDetailsByPath,
    FileUrls,
    OptionLabels,
    RecordActionState,
    Resource,
    ResourceRecord,
} from '@halogenhq/core';

export type ResourceFormProps = {
    resource: Resource;
    record?: ResourceRecord;
    optionLabels?: OptionLabels;
    fileUrls?: FileUrls;
    downloadUrls?: FileUrls;
    fileDetails?: FileDetailsByPath;
    // By the entry's name.
    entryUrls?: Record<string, string>;
    // What each action that runs on the server is for the user, by name.
    formActions?: Record<string, RecordActionState>;
};
