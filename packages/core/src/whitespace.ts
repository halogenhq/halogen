// The server trims Unicode White_Space. JavaScript's trim differs on U+0085 and U+FEFF.
/** @internal */
export function isBlankText(text: string): boolean {
    return /^\p{White_Space}*$/u.test(text);
}

/** @internal */
export function trimEnd(text: string): string {
    return text.replace(/\p{White_Space}+$/u, '');
}

/** @internal */
export function trim(text: string): string {
    return trimEnd(text.replace(/^\p{White_Space}+/u, ''));
}
