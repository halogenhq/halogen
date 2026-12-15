import { isObject } from './json';
import { trim } from './whitespace';
import type { Derive } from './contract.gen';

/**
 * The value that a field with `deriveFrom` takes from the other field's `value`, as `using` turns it. A template reads
 * the fields it names from `values`, the form's values.
 */
export function derive(using: Derive, value: unknown, values: Record<string, unknown> = {}): string {
    if (isObject(using)) return fill(using.template, values);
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
            return trim(text);
        default:
            throw new Error(`Unknown derivation ${JSON.stringify(using satisfies never)}`);
    }
}

/** The fields whose values a field derives from: the one it follows, or those that its template names. */
export function derivedFrom({ field, using }: { field: string; using: Derive }): string[] {
    return isObject(using) ? placeholders(using.template) : [field];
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

// The first letters of a name's first two words, which an avatar without a picture shows.
export function initials(name: string): string {
    return name
        .split(/\p{White_Space}+/u)
        .filter(Boolean)
        .slice(0, 2)
        .map((part) => part[0].toUpperCase())
        .join('');
}
