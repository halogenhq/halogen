import { getContext } from 'svelte';

const LEVELS = ['h2', 'h3', 'h4', 'h5', 'h6'] as const;

export type HeadingLevel = (typeof LEVELS)[number];

export function levelUnder(level: HeadingLevel): HeadingLevel {
    return LEVELS[LEVELS.indexOf(level) + 1] ?? 'h6';
}

// Whether the list lies on a card of its own, whose edges and padding its parts keep to. A table inside a card, as a
// widget's or a select's, lies on that one.
export const LIST_CARD = Symbol('halogen-list-card');

export const useIsOnCard = () => getContext<true | undefined>(LIST_CARD) ?? false;
