/**
 * `text` as a search compares it, whatever its case and accents, as the server's search folds them with `unaccent`:
 * "Hà Nội" and "ha noi" read the same, and so do "Đà Nẵng" and "da nang", whose `đ` no decomposition strips.
 */
export function foldSearch(text: string): string {
    return text.normalize('NFD').replace(/\p{M}/gu, '').replace(/[đĐ]/g, 'd').toLocaleLowerCase();
}
