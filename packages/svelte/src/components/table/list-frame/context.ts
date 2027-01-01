import { getContext } from 'svelte';

// Whether the list lies on a card of its own, whose edges and padding its parts keep to. A table inside a card, as a
// widget's or a select's, lies on that one.
export const LIST_CARD = Symbol('halogen-list-card');

export const useIsOnCard = () => getContext<true | undefined>(LIST_CARD) ?? false;
