import type { Derive } from './contract.gen';

/**
 * The value that a field with `deriveFrom` takes from the other field's `value`, as `using` turns it. A template reads
 * the fields it names from `values`, the form's values.
 */
export function derive(using: Derive, value: unknown, values: Record<string, unknown> = {}): string {
    if (typeof using === 'object') return fill(using.template, values);
    const text = value == null ? '' : String(value);
    switch (using) {
        case 'slug':
            return slug(text);
        case 'copy':
            return text;
        case 'lowercase':
            return text.toLowerCase();
        case 'uppercase':
            return text.toUpperCase();
        case 'trim':
            return text.replace(LEADING_BLANK, '').replace(TRAILING_BLANK, '');
        default:
            throw new Error(`Unknown derivation ${JSON.stringify(using satisfies never)}`);
    }
}

/** The fields whose values a field derives from: the one it follows, or those that its template names. */
export function derivedFrom({ field, using }: { field: string; using: Derive }): string[] {
    return typeof using === 'object' ? placeholders(using.template) : [field];
}

/** A `{name}`, or a brace written twice, which stands for itself. */
const PART = /\{\{|\}\}|\{([^{}]*)\}/g;

/** The names of a template's placeholders, in order. */
function placeholders(template: string): string[] {
    return [...template.matchAll(PART)].flatMap((match) => (match[1] === undefined ? [] : [match[1]]));
}

/** The template with each `{name}` replaced by the value of the field `name`, and no value as empty text. */
function fill(template: string, values: Record<string, unknown>): string {
    return template.replace(PART, (part: string, name: string | undefined) => {
        if (name === undefined) return part[0] as string;
        const value = values[name];
        return value == null ? '' : String(value);
    });
}

/** Unicode's White_Space at the start or the end of a text, which Rust's `str::trim` strips, as the server trims. */
const LEADING_BLANK = /^[\t\n\v\f\r \u0085\u00a0\u1680\u2000-\u200a\u2028\u2029\u202f\u205f\u3000]+/;
const TRAILING_BLANK = /[\t\n\v\f\r \u0085\u00a0\u1680\u2000-\u200a\u2028\u2029\u202f\u205f\u3000]+$/;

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
