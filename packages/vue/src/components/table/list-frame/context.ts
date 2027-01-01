import { inject, type InjectionKey } from 'vue';

// Whether the list lies on a card of its own, whose edges and padding its parts keep to. A table inside a card, as a
// widget's or a select's, lies on that one.
export const LIST_CARD: InjectionKey<boolean> = Symbol('list-card');

export const useIsOnCard = () => inject(LIST_CARD, false);
