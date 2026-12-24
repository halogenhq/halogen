// Where a popup or a dialog that leaves its place in the page renders. Undefined on the server, where none is open.
export const body = typeof document === 'undefined' ? undefined : document.body;
