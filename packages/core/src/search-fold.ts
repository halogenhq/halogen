// As the server's search folds case and accents with `unaccent`: "Hà Nội" reads as "ha noi", and "Đà Nẵng" as "da
// nang", whose `đ` no decomposition strips.
export function foldSearch(text: string): string {
    return text.normalize('NFD').replace(/\p{M}/gu, '').replace(/[đĐ]/g, 'd').toLocaleLowerCase();
}

// Whether each word of `query` starts a word of `text`, folded alike: "new po" matches "New post" and "bai" matches
// "Bài viết". Letters that only follow each other across words don't, as "react" in "Create comment".
export function startsWords(text: string, query: string): boolean {
    const words = foldSearch(text).split(/[\s\p{P}]+/u);
    return foldSearch(query)
        .split(/\s+/)
        .filter((word) => word !== '')
        .every((word) => words.some((part) => part.startsWith(word)));
}
