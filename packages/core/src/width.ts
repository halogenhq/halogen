import type { TextInput, Width } from './contract.gen';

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

export function modalWidth(width: Width | null | undefined, fallback: Width): string {
    return MODAL_WIDTHS[width ?? fallback];
}

// A code of this many characters at most, such as a country's or a postcode, fits the code's width.
const SHORT_CODE = 8;

// The longest placeholder that a number's width shows whole, at the size that a phone draws it.
const SHORT_PLACEHOLDER = 10;

// The class that narrows a text input to what it holds, as a number, an amount of money
// or a short code. Any other text spans its column, and a narrower column narrows these too.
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
