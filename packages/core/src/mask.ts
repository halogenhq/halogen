import { decimalParts, readDigits, shifted } from './format';
import { trim } from './whitespace';
import type { Mask } from './contract.gen';

/** A money mask's separators and the digits of its fraction. */
type MoneyMask = Extract<Mask, { money: unknown }>['money'];

/**
 * A number as a money mask shows it, with its thousands grouped and its fraction at the mask's precision, such as
 * `1,250,000` or `19.90`. An empty value shows nothing, and text that isn't a number shows as it is.
 */
export function formatMoney(value: unknown, money: MoneyMask): string {
    if (value == null) return '';
    const text = trim(String(value));
    if (!text) return '';
    // A small number can arrive in exponential notation even when the user typed a decimal.
    const match = decimalParts(
        typeof value === 'number' && text.includes('e')
            ? value.toLocaleString('en', { useGrouping: false, maximumSignificantDigits: 21 })
            : text,
    );
    if (!match) return String(value);
    const [, sign, whole, fraction = ''] = match;
    const { precision } = money;
    const digits = (whole || '0') + fraction.slice(0, precision).padEnd(precision, '0');
    const rounded = BigInt(digits) + (fraction[precision] >= '5' ? 1n : 0n);
    const [integer, decimals] = shifted(String(rounded), precision).split('.');
    const grouped = integer.replace(/\B(?=(\d{3})+(?!\d))/g, money.thousands);
    return (sign === '-' ? '-' : '') + grouped + (decimals ? money.decimal + decimals : '');
}

/**
 * What a money mask writes for `text` as typed: the number that it reads once its separators are dropped, `null` for
 * an empty input, or the text as typed when it isn't a number, which the server then refuses.
 */
export function parseMoney(text: string, money: MoneyMask): number | string | null {
    const typed = trim(text);
    if (typed === '') return null;
    const plain = typed.split(money.thousands).join('').split(money.decimal).join('.');
    return !plain.startsWith('+') && decimalParts(plain) ? readDigits(plain) : text;
}

/**
 * `text` written through a pattern mask, such as `99-aaaa`: `9` takes a digit, `a` a letter and `*` either, and any
 * other character of the pattern is typed for the user. A character that its place doesn't take is dropped, and the
 * text stops where the pattern does.
 */
export function formatPattern(text: string, pattern: string): string {
    let written = '';
    let index = 0;
    for (const char of text) {
        // The pattern's characters up to its next slot are typed for the user, and a typed one that matches is theirs.
        let typed = false;
        while (index < pattern.length && !isSlot(pattern[index]) && !typed) {
            typed = char === pattern[index];
            written += pattern[index];
            index += 1;
        }
        if (typed) continue;
        if (index >= pattern.length) break;
        if (fits(char, pattern[index])) {
            written += char;
            index += 1;
        }
    }
    return written;
}

function isSlot(char: string) {
    return char === '9' || char === 'a' || char === '*';
}

function fits(char: string, slot: string) {
    if (slot === '9') return /[0-9]/.test(char);
    if (slot === 'a') return /[A-Za-z]/.test(char);
    return /[A-Za-z0-9]/.test(char);
}
