// In a sentence the underline tells the link from its words, which its colour alone doesn't (WCAG 1.4.1).
export const AUTH_LINK =
    'relative inline-block rounded-sm hit-area text-primary-text underline underline-offset-4 outline-ring hover:no-underline focus-visible:outline-2 focus-visible:outline-offset-2';

// On a line of its own under the form, a secondary way on is quieter than the form's button.
export const SECONDARY =
    'relative hit-area self-center rounded-sm text-sm pointer-coarse:py-0.5 text-muted-foreground underline decoration-input underline-offset-4 outline-ring hover:text-foreground hover:decoration-current focus-visible:outline-2 focus-visible:outline-offset-2';

// Two links under each other, whose targets don't overlap on a touch screen.
export const AUTH_LINKS = 'flex flex-col items-center gap-2 pointer-coarse:gap-5';

// A choice named by the host or its provider wraps a name longer than the card.
export const WRAPS = 'h-auto py-1.5 text-center whitespace-normal';

// The words of a separator cover its rule with the surface they are on: the card's, or the page's on a phone.
export const ON_CARD = 'my-0 sm:*:data-[slot=field-separator-content]:bg-card';
