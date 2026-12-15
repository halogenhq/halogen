// Keep the locale parser with the inputs so that reading a stored form value doesn't load it.
import { parseNumber } from '@ui-sdk/core/number';
import { plainNumber, readDigits } from './format';
import { trim } from './whitespace';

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

// The plain text of `typed`, which `locale` reads as `number`, with every digit that a double would round away.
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

// An amount of `currency` is grouped, with the currency's decimal places and without its symbol, which sits beside the
// input, as "2.500.000" for đồng in Vietnamese. Any other number isn't grouped, as a year or a count is typed. Text
// that isn't a number shows as it is.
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

// Such as 0 for đồng and 2 for euros.
function currencyDigits(locale: string, currency: string): number {
    return new Intl.NumberFormat(locale, { style: 'currency', currency }).resolvedOptions().maximumFractionDigits ?? 0;
}

// In reading order: "₫" is at the end in Vietnamese and at the start in English.
export function currencyAffix(locale: string, currency: string): { symbol: string; side: 'start' | 'end' } {
    const parts = new Intl.NumberFormat(locale, { style: 'currency', currency }).formatToParts(1);
    const symbol = parts.findIndex((part) => part.type === 'currency');
    const number = parts.findIndex((part) => part.type === 'integer');
    return { symbol: parts[symbol]?.value ?? currency, side: symbol > number ? 'end' : 'start' };
}
