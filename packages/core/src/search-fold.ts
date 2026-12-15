// As the server's search folds case and accents with `unaccent`: "Hà Nội" reads as "ha noi", and "Đà Nẵng" as "da
// nang", whose `đ` no decomposition strips.
export function foldSearch(text: string): string {
    return text.normalize('NFD').replace(/\p{M}/gu, '').replace(/[đĐ]/g, 'd').toLocaleLowerCase();
}
