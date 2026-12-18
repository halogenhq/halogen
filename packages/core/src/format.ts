import { trim, trimEnd } from './whitespace';
import type { NumberFormat } from './contract.gen';

export function decimalParts(text: string) {
    const parts = /^([+-]?)(\d*)(?:\.(\d*))?$/.exec(text);
    return parts && (parts[2] || parts[3]) ? parts : null;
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

// `locale` is the page's formatting locale (`panel.formattingLocale`), or the format's own, so that a form, a card, a
// column and a widget write a number alike, whatever the viewer's browser. A decimal column's value may arrive as a
// string. Null when the value isn't a number.
export function formatNumber(
    value: unknown,
    { decimalPlaces, currency, divideBy, locale, compact }: NumberFormat & { locale: string },
): string | null {
    const text = typeof value === 'string' ? trim(value) : '';
    const number = typeof value === 'number' ? value : text ? plainNumber(text) : NaN;
    if (!Number.isFinite(number)) return null;
    const digits = decimalPlaces ?? undefined;
    // A decimal's text formats exactly, past the 15 or so significant digits that a number keeps, and so does its
    // division by a power of ten, which only moves its decimal point.
    const exact = text ? (divideBy ? divided(text, divideBy) : text) : null;
    const amount = exact ?? (divideBy ? number / divideBy : number);
    return new Intl.NumberFormat(locale, {
        ...(currency ? { style: 'currency', currency } : {}),
        ...(compact ? { notation: 'compact' } : {}),
        minimumFractionDigits: digits,
        maximumFractionDigits: digits,
    }).format(amount as number | Intl.StringNumericLiteral);
}

// The decimal `text` divided by `divisor`, when the divisor is a power of ten, or null.
function divided(text: string, divisor: number): string | null {
    const places = Math.log10(divisor);
    const match = decimalParts(text);
    if (!Number.isInteger(places) || !match) return null;
    if (places === 0) return text;
    const [, sign, whole, fraction = ''] = match;
    return sign + shifted(whole + fraction, places + fraction.length);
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
