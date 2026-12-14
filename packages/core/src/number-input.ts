// Keep the locale parser with the inputs so that reading a stored form value doesn't load it.
import { parseNumber } from '@ui-sdk/core/number';
import { plainNumber, readDigits } from './format';
import { trim } from './whitespace';

/** The number format that a number input reads and shows its value in: an amount of `currency`, or a plain number. */
function inputFormat(currency?: string | null): Intl.NumberFormatOptions | undefined {
    return currency ? { style: 'currency', currency } : undefined;
}

// Stored values and unmasked digits are plain decimals. Only the input needs the locale parser.
export function readNumber(text: string, locale?: string, currency?: string | null): number | string | null {
    if (locale === undefined) return readDigits(text);
    const typed = trim(text);
    if (!typed) return null;
    if (typed.includes('\ufeff')) return text;
    const format = inputFormat(currency);
    const number = parseNumber(typed, locale, format);
    if (number === null) return text;
    // Up to 15 decimal digits round-trip without rebuilding the locale's digit map.
    return typed.length < 16 ? number : readDigits(exactDigits(typed, number, locale, format));
}

/**
 * The plain text of `typed`, a number that `locale` reads as `number`: its sign, its whole digits and any fraction
 * that isn't zero, read through the locale's own digits and decimal separator.
 */
function exactDigits(typed: string, number: number, locale: string, format?: Intl.NumberFormatOptions): string {
    const formatter = new Intl.NumberFormat(locale, { ...format, useGrouping: false, minimumFractionDigits: 1 });
    const decimal = formatter.formatToParts(1.5).find((part) => part.type === 'decimal')?.value ?? '.';
    const plain = new Intl.NumberFormat(locale);
    const digits = new Map(Array.from({ length: 10 }, (_, digit) => [plain.format(digit), String(digit)]));
    const read = (part: string) =>
        Array.from(part, (char) => digits.get(char) ?? (/\d/.test(char) ? char : '')).join('');
    const at = typed.lastIndexOf(decimal);
    const whole = read(at === -1 ? typed : typed.slice(0, at));
    const fraction = at === -1 ? '' : read(typed.slice(at + decimal.length));
    return `${number < 0 ? '-' : ''}${whole}${fraction ? `.${fraction}` : ''}`;
}

/**
 * The text that a number input shows for `value` in `locale`: an amount of `currency` grouped, with the currency's
 * decimal places and without its symbol, which sits beside the input, as "2.500.000" for đồng in Vietnamese; any other
 * number without grouping, as a year or a count is typed, with the locale's decimal separator, as "1,5". A decimal's
 * text keeps all its digits. An empty value shows nothing, and text that isn't a number shows as it is.
 */
export function numberInputText(value: unknown, locale: string, currency?: string | null): string {
    if (value == null || value === '') return '';
    const amount = typeof value === 'string' ? trim(value) : Number(value);
    if (amount === '') return '';
    if (!Number.isFinite(typeof amount === 'string' ? plainNumber(amount) : amount)) return String(value);
    const options: Intl.NumberFormatOptions = currency
        ? {
              maximumFractionDigits: currencyDigits(locale, currency),
              minimumFractionDigits: currencyDigits(locale, currency),
          }
        : { useGrouping: false, maximumFractionDigits: 20 };
    return new Intl.NumberFormat(locale, options).format(amount as number | Intl.StringNumericLiteral);
}

/** The decimal places of an amount of `currency`, such as 0 for đồng and 2 for euros. */
function currencyDigits(locale: string, currency: string): number {
    return new Intl.NumberFormat(locale, { style: 'currency', currency }).resolvedOptions().maximumFractionDigits ?? 0;
}

/**
 * The symbol of `currency` in `locale`, and on which side of the amount the locale writes it, as "₫" at the end in
 * Vietnamese and at the start in English, in reading order.
 */
export function currencyAffix(locale: string, currency: string): { symbol: string; side: 'start' | 'end' } {
    const parts = new Intl.NumberFormat(locale, { style: 'currency', currency }).formatToParts(1);
    const symbol = parts.findIndex((part) => part.type === 'currency');
    const number = parts.findIndex((part) => part.type === 'integer');
    return { symbol: parts[symbol]?.value ?? currency, side: symbol > number ? 'end' : 'start' };
}
