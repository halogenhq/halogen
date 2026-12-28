import { decimalParts, decimalText, digitsAt, readDigits, shifted } from './format';
import { trim } from './whitespace';
import type { Mask } from './contract.gen';

export type MoneyMask = Extract<Mask, { money: unknown }>['money'];

// Such as `1,250,000` or `19.90`. Text that isn't a number shows as it is.
export function formatMoney(value: unknown, money: MoneyMask): string {
    if (value == null) return '';
    const text = trim(String(value));
    if (!text) return '';
    const match = decimalParts(typeof value === 'number' ? decimalText(value) : text);
    if (!match) return String(value);
    const [, sign, whole, fraction = ''] = match;
    const { precision } = money;
    const [integer, decimals] = shifted(digitsAt(whole, fraction, precision), precision).split('.');
    const grouped = integer.replace(/\B(?=(\d{3})+(?!\d))/g, money.thousands);
    return (sign === '-' ? '-' : '') + grouped + (decimals ? money.decimal + decimals : '');
}

// `null` for an empty input, or the text as typed when it isn't a number, which the server then refuses.
export function parseMoney(text: string, money: MoneyMask): number | string | null {
    const typed = trim(text);
    if (typed === '') return null;
    const plain = typed.split(money.thousands).join('').split(money.decimal).join('.');
    return !plain.startsWith('+') && decimalParts(plain) ? readDigits(plain) : text;
}

// In a pattern such as `99-aaaa`, `9` takes a digit, `a` a letter and `*` either, and any other character is typed for
// the user. A character that its place doesn't take is dropped.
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
