// The props of a list's page that change with its query, which a reload of a list that scrolls infinitely resets rather
// than merges. A module of its own, so that the assistant's chunk reads them without the list's.
export const RECORD_PROPS = [
    'records',
    'groups',
    'boardColumns',
    'plannerRows',
    'can',
    'recordParents',
    'recordUrls',
    'recordActions',
    'bulkActions',
    'recordVersions',
    'recordIconNodes',
    'filterForms',
    'filterIndicators',
    'searchCapped',
    'pageSummaries',
];
