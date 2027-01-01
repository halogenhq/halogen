import { trim, trimEnd } from './whitespace';
import type { NumberFormat } from './contract.gen';

export function decimalParts(text: string) {
    const parts = /^([+-]?)(\d*)(?:\.(\d*))?$/.exec(text);
    return parts && (parts[2] || parts[3]) ? parts : null;
}

// A small number has an exponent in its own text even when the user typed a decimal.
export function decimalText(value: number | string): string {
    const text = String(value);
    return typeof value === 'number' && text.includes('e')
        ? value.toLocaleString('en', { useGrouping: false, maximumSignificantDigits: 21 })
        : text;
}

// Number accepts U+FEFF as whitespace even after the server's trim rule has kept it.
export function plainNumber(text: string): number {
    return text.includes('\ufeff') ? NaN : Number(text);
}

// Keep the digits if JSON would round an integer or lose a decimal place.
export function readDigits(text: string): number | string | null {
    const typed = trim(text);
    if (!typed) return null;
    const number = plainNumber(typed);
    if (!Number.isFinite(number)) return text;
    const unsafe = Number.isInteger(number) && !Number.isSafeInteger(number);
    if (!unsafe && typed.length < 16) return number;
    const parts = decimalParts(typed);
    if (!parts) return unsafe ? text : number;
    const [, sign, integer, decimals = ''] = parts;
    const fraction = decimals.replace(/0+$/, '');
    const whole = integer.replace(/^0+/, '') || '0';
    const digits = (sign === '-' ? '-' : '') + whole + (fraction ? '.' + fraction : '');
    return unsafe || String(number) !== digits ? digits : number;
}

// The digits of the minor unit of the currencies that haven't two, by ISO 4217 (`conformance/vectors/codes.json`). A
// browser's `Intl` has CLDR's, which are 0 for others too, such as IDR and HUF.
export const MINOR_UNITS: Readonly<Record<string, number>> = {
    BHD: 3,
    BIF: 0,
    CLF: 4,
    CLP: 0,
    DJF: 0,
    GNF: 0,
    IQD: 3,
    ISK: 0,
    JOD: 3,
    JPY: 0,
    KMF: 0,
    KRW: 0,
    KWD: 3,
    LYD: 3,
    OMR: 3,
    PYG: 0,
    RWF: 0,
    TND: 3,
    UGX: 0,
    UYI: 0,
    UYW: 4,
    VND: 0,
    VUV: 0,
    XAF: 0,
    XOF: 0,
    XPF: 0,
};

// The digits that an amount in minor units has after its decimal point, 2 for USD, or undefined for any other number.
export function minorDigits({ currency, minorUnits }: NumberFormat): number | undefined {
    return minorUnits && currency ? (MINOR_UNITS[currency] ?? 2) : undefined;
}

// `locale` is the page's formatting locale (`panel.formattingLocale`), or the format's own, so that a form, a card, a
// column and a widget write a number alike, whatever the viewer's browser. A decimal column's value may arrive as a
// string. Null when the value isn't a number.
export function formatNumber(
    value: unknown,
    { decimalPlaces, currency, divideBy, minorUnits, locale, compact }: NumberFormat & { locale: string },
): string | null {
    const text = typeof value === 'string' ? trim(value) : '';
    const number = typeof value === 'number' ? value : text ? plainNumber(text) : NaN;
    if (!Number.isFinite(number)) return null;
    const minor = minorDigits({ currency, minorUnits });
    const digits = decimalPlaces ?? (compact ? undefined : minor);
    const divisor = minor === undefined ? divideBy : 10 ** minor;
    // A decimal's text formats exactly, past the 15 or so significant digits that a number keeps, and so does its
    // division by a power of ten, which only moves its decimal point.
    const exact = text ? (divisor ? divided(text, divisor) : text) : null;
    const amount = exact ?? (divisor ? number / divisor : number);
    return new Intl.NumberFormat(locale, {
        ...(currency ? { style: 'currency', currency } : {}),
        ...(compact ? { notation: 'compact' } : {}),
        minimumFractionDigits: digits,
        maximumFractionDigits: digits,
        // What rounds to zero has no sign.
        signDisplay: 'negative',
    }).format(amount as number | Intl.StringNumericLiteral);
}

// The decimal `text` divided by `divisor`, when the divisor is a power of ten, or null.
export function divided(text: string, divisor: number): string | null {
    const places = Math.log10(divisor);
    const match = decimalParts(text);
    if (!Number.isInteger(places) || !match) return null;
    if (places === 0) return text;
    const [, sign, whole, fraction = ''] = match;
    return sign + shifted(whole + fraction, places + fraction.length);
}

// The digits of a number at `places` after its decimal point, rounded and without the point: 1999 of 19.99 at 2.
export function digitsAt(whole: string, fraction: string, places: number): string {
    const digits = (whole || '0') + fraction.slice(0, places).padEnd(places, '0');
    return String(BigInt(digits) + (fraction[places] >= '5' ? 1n : 0n));
}

export function shifted(text: string, places: number): string {
    if (places === 0) return text;
    const digits = text.padStart(places + 1, '0');
    return digits.slice(0, -places) + '.' + digits.slice(-places);
}

// Words are what the viewer's locale segments, so text without spaces between its words cuts too.
export function limitWords(text: string, count: number): { text: string; cut: boolean } {
    const segments = new Intl.Segmenter(undefined, { granularity: 'word' }).segment(text);
    let words = 0;
    for (const segment of segments) {
        if (!segment.isWordLike) continue;
        if (words === count) return { text: `${trimEnd(text.slice(0, segment.index))}…`, cut: true };
        words += 1;
    }
    return { text, cut: false };
}

export function splitList(text: string, separator: string): string[] {
    return text
        .split(separator)
        .map(trim)
        .filter((item) => item !== '');
}

// A size that a field sets in kilobytes, as the locale writes it: 512 kB, or 2 MB from 1024 up.
export function formatKilobytes(kilobytes: number, locale: string): string {
    const megabytes = kilobytes >= 1024;
    return new Intl.NumberFormat(locale, {
        style: 'unit',
        unit: megabytes ? 'megabyte' : 'kilobyte',
        maximumFractionDigits: 1,
    }).format(megabytes ? kilobytes / 1024 : kilobytes);
}
