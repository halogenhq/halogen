// What a list's page loads after its rows, each provided on its own, so that it draws what shows it and not the list.

// `() => Record<string, number> | null | undefined`.
export const TAB_COUNTS = Symbol('halogen-tab-counts');

// Where the page shows the tabs' counts, beside the list's chart, while it does.
export const COUNTS_PLACE = Symbol('halogen-counts-place');

export type CountsPlace = { readonly element: HTMLElement | null };

// `() => FooterSummaries | null | undefined`.
export const SUMMARIES = Symbol('halogen-summaries');
