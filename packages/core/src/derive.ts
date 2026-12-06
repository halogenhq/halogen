import type { Derive } from './schema.gen';

/** The value that a field with `deriveFrom` takes from the other field's `value`, as `using` turns it. */
export function derive(using: Derive, value: unknown): string {
    const text = value == null ? '' : String(value);
    switch (using) {
        case 'slug':
            return slug(text);
        case 'copy':
            return text;
        case 'lowercase':
            return text.toLowerCase();
        default:
            throw new Error(`Unknown derivation ${JSON.stringify(using satisfies never)}`);
    }
}

const LETTER_OR_DIGIT = /[\p{Alphabetic}\p{N}]/u;
const SEPARATOR = /[\p{White_Space}_-]/u;

/**
 * `text` as a URL slug, as laravel-rust's `Str::slug` writes it, so that a slug the browser derives is the one the
 * server would: letters and digits in lowercase, of any script, with one `-` for each run of whitespace, `-` and `_`
 * between them, and `@` as the word `at`. Any other character is dropped, so "Laravel's App" is `laravels-app`.
 */
export function slug(text: string): string {
    let slug = '';
    let separates = false;
    for (const character of text.replaceAll('@', '-at-').toLowerCase()) {
        if (LETTER_OR_DIGIT.test(character)) {
            if (separates && slug !== '') slug += '-';
            slug += character;
            separates = false;
        } else if (SEPARATOR.test(character)) {
            separates = true;
        }
    }
    return slug;
}
