import { computed, inject, type ComputedRef, type InjectionKey } from 'vue';

// A card, a card with tighter padding, or the content alone under its title.
export type SectionVariant = 'card' | 'compact' | 'flat';

// `beside` where the sections' titles stand beside the card.
export type CardAround = boolean | 'beside';

export const IN_CARD: InjectionKey<ComputedRef<CardAround>> = Symbol('halogen-in-card');

// Whether a card around the sections, as a form's own, already draws their surface.
export function useInCard(): ComputedRef<CardAround> {
    return inject(
        IN_CARD,
        computed(() => false),
    );
}

// The column of an aside section's card, for what follows one in a form's field group, such as its actions. A bar that
// sticks needs the tall form as its parent, so it takes the column's width and place rather than a grid's.
export const ASIDE_COLUMN = '@3xl/field-group:ms-auto @3xl/field-group:w-[min(48rem,calc(100%-13.5rem))]';

// The same column of a form's card whose titles stand beside it, with the card's inset once they do.
export const CARD_COLUMN = `${ASIDE_COLUMN} @3xl/field-group:px-(--card-spacing)`;
