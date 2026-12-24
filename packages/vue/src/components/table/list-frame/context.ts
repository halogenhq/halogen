import { inject, type InjectionKey } from 'vue';

const LEVELS = ['h2', 'h3', 'h4', 'h5', 'h6'] as const;

export type HeadingLevel = (typeof LEVELS)[number];

export function levelUnder(level: HeadingLevel): HeadingLevel {
    return LEVELS[LEVELS.indexOf(level) + 1] ?? 'h6';
}

// Whether the list lies on a card of its own, whose edges and padding its parts keep to. A table inside a card, as a
// widget's or a select's, lies on that one.
export const LIST_CARD: InjectionKey<boolean> = Symbol('list-card');

export const useIsOnCard = () => inject(LIST_CARD, false);
