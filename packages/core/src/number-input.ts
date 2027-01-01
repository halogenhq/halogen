/** @module @internal */

// Keep the locale parser with the inputs so that reading a stored form value doesn't load it.
import { parseNumber, stepBy, stepFromKey } from '@ui-sdk/core/number';
import { decimalParts, decimalText, digitsAt, divided, minorDigits, plainNumber, readDigits } from './format';
import { formatMoney, parseMoney, type MoneyMask } from './mask';
import { trim } from './whitespace';
import type { TextInput } from './contract.gen';

type NumberInput = Pick<TextInput, 'currency' | 'mask' | 'minorUnits'>;

// An amount of a currency that its field hasn't chosen yet is a number too.
export function isNumberInput({ type, currency, currencyFrom }: TextInput): boolean {
    return type === 'number' || !!currency || !!currencyFrom;
}

function moneyMask({ mask }: NumberInput): MoneyMask | undefined {
    return mask && 'money' in mask ? mask.money : undefined;
}

function inputFormat(currency?: string | null): Intl.NumberFormatOptions | undefined {
    return currency ? { style: 'currency', currency } : undefined;
}

// Stored values and unmasked digits are plain decimals. Only the input needs the locale parser. An amount in minor units
// is typed as the amount and written as what the column counts, 1999 for "19.99".
export function readNumber(text: string, locale?: string, input: NumberInput = {}): number | string | null {
    if (locale === undefined) return readDigits(text);
    const money = moneyMask(input);
    if (money) return inMinorUnits(parseMoney(text, money), input);
    const typed = trim(text);
    if (!typed) return null;
    if (typed.includes('\ufeff')) return text;
    const format = inputFormat(input.currency);
    const number = parseNumber(typed, locale, format);
    if (number === null) return text;
    // Up to 15 decimal digits round-trip without rebuilding the locale's digit map.
    return inMinorUnits(typed.length < 16 ? number : readDigits(exactDigits(typed, number, locale, format)), input);
}

// Rounded to a whole unit, as the input shows it. The decimal point moves in the text, so no float changes a digit.
function inMinorUnits(amount: number | string | null, input: NumberInput): number | string | null {
    const places = minorDigits(input);
    const match = places === undefined || amount === null ? null : decimalParts(decimalText(amount));
    if (places === undefined || !match) return amount;
    const [, sign, whole, fraction = ''] = match;
    const digits = digitsAt(whole, fraction, places);
    return readDigits((sign === '-' && digits !== '0' ? '-' : '') + digits);
}

// The amount that a value in minor units is, 19.99 for 1999, and any other value itself.
export function amountOf<T extends number | null | undefined>(value: T, input: NumberInput): T | number;
export function amountOf<T>(value: T, input: NumberInput): T | number | string;
export function amountOf(value: unknown, input: NumberInput): unknown {
    const places = minorDigits(input);
    const amount = places && (typeof value === 'number' || typeof value === 'string') ? trim(String(value)) : '';
    const moved = places && amount ? divided(amount, 10 ** places) : null;
    if (moved === null) return value;
    return typeof value === 'number' ? Number(moved) : moved;
}

// The keyboard of an amount whose digits after the point are known: a whole one's has no point.
export function amountInputMode(input: NumberInput): 'decimal' | 'numeric' | undefined {
    const places = moneyMask(input)?.precision ?? minorDigits(input);
    return places === undefined ? undefined : places > 0 ? 'decimal' : 'numeric';
}

// What the arrows step by, in the value's own units: one of the currency, or what the field sets.
export function stepOf(input: NumberInput & Pick<TextInput, 'step'>): number {
    return input.step ?? 10 ** (minorDigits(input) ?? 0);
}

// What an input without bounds shows after `event`, or null for a key that steps no number. Text that isn't a number, or
// whose digits one would round, stays as it is.
export function steppedText(
    text: string,
    event: Parameters<typeof stepFromKey>[0],
    locale: string,
    step: number,
): string | null {
    // Left, Right, Home and End stay the caret's.
    const move = stepFromKey(event, { arrows: 'vertical' });
    if (!move?.direction) return null;
    const from = readNumber(text, locale) ?? 0;
    if (typeof from === 'string') return text;
    return numberInputText(stepBy(from, move, { min: -Infinity, max: Infinity, step }), locale);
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

// An amount of money is grouped, with its currency's decimal places and without its symbol, which sits beside the input,
// as "2.500.000" for đồng in Vietnamese. Any other number isn't grouped, as a year or a count is typed. Text that isn't
// a number shows as it is.
export function numberInputText(value: unknown, locale: string, input: NumberInput = {}): string {
    if (value == null || value === '') return '';
    const amount = typeof value === 'string' ? trim(value) : Number(value);
    if (amount === '') return '';
    if (!Number.isFinite(typeof amount === 'string' ? plainNumber(amount) : amount)) return String(value);
    const minor = minorDigits(input);
    const shown = minor ? amountOf(decimalText(amount), input) : amount;
    const money = moneyMask(input);
    if (money) return formatMoney(shown, money);
    const digits = input.currency ? (minor ?? currencyDigits(locale, input.currency)) : undefined;
    const options: Intl.NumberFormatOptions =
        digits === undefined
            ? { useGrouping: false, maximumFractionDigits: 20 }
            : { maximumFractionDigits: digits, minimumFractionDigits: digits };
    return new Intl.NumberFormat(locale, options).format(shown as number | Intl.StringNumericLiteral);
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
