import type { TextInput, Width } from './contract.gen';

/** @internal */
export const MAX_WIDTHS: Record<Width, string> = {
    sm: 'max-w-sm',
    md: 'max-w-md',
    lg: 'max-w-lg',
    xl: 'max-w-xl',
    '2xl': 'max-w-2xl',
    '3xl': 'max-w-3xl',
    '4xl': 'max-w-4xl',
    '5xl': 'max-w-5xl',
    '6xl': 'max-w-6xl',
    '7xl': 'max-w-7xl',
    full: 'max-w-none',
};

// A page's around a form of the width, with the page's own padding.
const FORM_PAGE_WIDTHS: Record<Width, string> = {
    sm: 'max-w-[calc(var(--container-sm)+(--spacing(12)))]',
    md: 'max-w-[calc(var(--container-md)+(--spacing(12)))]',
    lg: 'max-w-[calc(var(--container-lg)+(--spacing(12)))]',
    xl: 'max-w-[calc(var(--container-xl)+(--spacing(12)))]',
    '2xl': 'max-w-[calc(var(--container-2xl)+(--spacing(12)))]',
    '3xl': 'max-w-[calc(var(--container-3xl)+(--spacing(12)))]',
    '4xl': 'max-w-[calc(var(--container-4xl)+(--spacing(12)))]',
    '5xl': 'max-w-[calc(var(--container-5xl)+(--spacing(12)))]',
    '6xl': 'max-w-[calc(var(--container-6xl)+(--spacing(12)))]',
    '7xl': 'max-w-[calc(var(--container-7xl)+(--spacing(12)))]',
    full: 'max-w-none',
};

// A page's content, within the width that the host sets and, where a form is all that it shows, the form's. A dashboard
// and a list, which hold no long lines to read, go on to 96rem unless the host sets one.
/** @internal */
export function pageWidth(set: Width | null | undefined, form: Width | undefined, isWide = false): string {
    if (isWide && !set) return 'max-w-(--breakpoint-2xl)';
    const widths = Object.keys(MAX_WIDTHS);
    if (form && widths.indexOf(form) < widths.indexOf(set ?? '7xl')) return FORM_PAGE_WIDTHS[form];
    return MAX_WIDTHS[set ?? '7xl'];
}

// A modal's, which override the dialog's and the sheet's own from the `sm` breakpoint up.
const MODAL_WIDTHS: Record<Width, string> = {
    sm: 'sm:max-w-sm!',
    md: 'sm:max-w-md!',
    lg: 'sm:max-w-lg!',
    xl: 'sm:max-w-xl!',
    '2xl': 'sm:max-w-2xl!',
    '3xl': 'sm:max-w-3xl!',
    '4xl': 'sm:max-w-4xl!',
    '5xl': 'sm:max-w-5xl!',
    '6xl': 'sm:max-w-6xl!',
    '7xl': 'sm:max-w-7xl!',
    full: 'sm:max-w-[calc(100%-2rem)]!',
};

/** @internal */
export function modalWidth(width: Width | null | undefined, fallback: Width): string {
    return MODAL_WIDTHS[width ?? fallback];
}

// A code of this many characters at most, such as a country's or a postcode, fits the code's width.
const SHORT_CODE = 8;

// The longest placeholder that a number's width shows whole, at the size that a phone draws it.
const SHORT_PLACEHOLDER = 10;

// The class that narrows a text input to what it holds, as a number, an amount of money
// or a short code. Any other text spans its column, and a narrower column narrows these too.
/** @internal */
export function fieldWidth(
    input: Pick<TextInput, 'currency' | 'mask' | 'type' | 'maxLength' | 'prefix' | 'suffix' | 'placeholder'>,
): string | undefined {
    if (input.currency || (input.mask && 'money' in input.mask)) return 'max-w-52';
    if (input.type === 'number') {
        return (input.placeholder?.length ?? 0) > SHORT_PLACEHOLDER ? 'max-w-52' : 'max-w-32';
    }
    const short = input.maxLength != null && input.maxLength <= SHORT_CODE;
    const plain = !input.type && !input.mask && !input.prefix && !input.suffix;
    return short && plain ? 'max-w-32' : undefined;
}

// An alert dialog on a phone, as a sheet from the bottom.
/** @internal */
export const PHONE_SHEET = [
    'max-sm:inset-x-0 max-sm:top-auto max-sm:bottom-0 max-sm:max-h-[88dvh] max-sm:max-w-none! max-sm:translate-none!',
    'max-sm:overflow-y-auto max-sm:rounded-t-2xl max-sm:rounded-b-none',
    'max-sm:pb-[calc(--spacing(4)+env(safe-area-inset-bottom))]',
    'max-sm:data-closed:slide-out-to-bottom max-sm:data-closed:zoom-out-100',
    'max-sm:data-open:slide-in-from-bottom max-sm:data-open:zoom-in-100',
];
