/**
 * `@halogenhq/core/number-input`: how a number input reads what is typed in the page's formatting locale, and what it
 * shows, apart from the main entry, since only the forms' inputs run it.
 */
import { parseNumber } from '@ui-sdk/core/number';

/** The number format that a number input reads and shows its value in: an amount of `currency`, or a plain number. */
function inputFormat(currency?: string | null): Intl.NumberFormatOptions | undefined {
    return currency ? { style: 'currency', currency } : undefined;
}

/**
 * What a number input writes for `text` as typed in `locale`, the page's formatting locale, with its decimal and
 * grouping separators, and for an amount of `currency` its symbol too, as "2.500.000 ₫" or "2,500,000" for Vietnamese
 * đồng: the number that it reads, `null` for an empty input, or the text as typed when the locale can't read it, which
 * the server then refuses as a field error, never a zero. A whole number that a double can't hold exactly, as an
 * `i64` beyond 2^53, is written as its digits in plain text, such as "9007199254740993", so the server decodes the
 * number that was typed rather than its nearest double.
 */
export function readNumber(text: string, locale: string, currency?: string | null): number | string | null {
    const typed = text.trim();
    if (typed === '') return null;
    const format = inputFormat(currency);
    const number = parseNumber(typed, locale, format);
    if (number === null) return text;
    return Number.isInteger(number) && !Number.isSafeInteger(number)
        ? exactDigits(typed, number, locale, format)
        : number;
}

/**
 * The plain text of `typed`, a number that `locale` reads as `number`: its sign, its whole digits and any fraction
 * that isn't zero, read through the locale's own digits and decimal separator.
 */
function exactDigits(typed: string, number: number, locale: string, format?: Intl.NumberFormatOptions): string {
    const formatter = new Intl.NumberFormat(locale, { ...format, useGrouping: false, minimumFractionDigits: 1 });
    const decimal = formatter.formatToParts(1.5).find((part) => part.type === 'decimal')?.value ?? '.';
    const digits = new Map(
        Array.from({ length: 10 }, (_, digit) => [new Intl.NumberFormat(locale).format(digit), String(digit)]),
    );
    const read = (part: string) =>
        Array.from(part, (char) => digits.get(char) ?? (/\d/.test(char) ? char : '')).join('');
    const at = typed.lastIndexOf(decimal);
    const whole = read(at === -1 ? typed : typed.slice(0, at)).replace(/^0+(?=\d)/, '');
    const fraction = at === -1 ? '' : read(typed.slice(at + decimal.length)).replace(/0+$/, '');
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
    const number = typeof value === 'number' ? value : Number(value);
    if (!Number.isFinite(number)) return String(value);
    const options: Intl.NumberFormatOptions = currency
        ? {
              maximumFractionDigits: currencyDigits(locale, currency),
              minimumFractionDigits: currencyDigits(locale, currency),
          }
        : { useGrouping: false, maximumFractionDigits: 20 };
    const amount = typeof value === 'string' ? (value.trim() as Intl.StringNumericLiteral) : number;
    return new Intl.NumberFormat(locale, options).format(amount);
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
