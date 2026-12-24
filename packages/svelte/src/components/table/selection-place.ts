// Where the selection's bar shows: over the table's header, or in the row above the cards. A list whose records have no
// actions to select them for shows none.
export const SELECTION_PLACE = Symbol('halogen-selection-place');

export type SelectionPlace = { element: HTMLElement | null; readonly shows: boolean };
