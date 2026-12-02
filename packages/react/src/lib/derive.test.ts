import { describe, expect, it } from 'vitest';
import { derive, slug } from '@/lib/derive';

describe('slug', () => {
    // The cases of laravel-rust's `slugs_keep_letters_and_digits_in_separated_words` with the `-` separator.
    it.each([
        ['user@host', 'user-at-host'],
        ['سلام دنیا', 'سلام-دنیا'],
        ['', ''],
        ['  Hello,   World!  ', 'hello-world'],
        ['My App!', 'my-app'],
        ["Laravel's App", 'laravels-app'],
        ['hello_world', 'hello-world'],
        ['Rust -- 2026', 'rust-2026'],
        ['Ünïcode Straße', 'ünïcode-straße'],
    ])('slugs %j as %j', (text, expected) => {
        expect(slug(text)).toBe(expected);
    });
});

describe('derive', () => {
    it('slugs, copies or lowercases the value, and reads no value as empty text', () => {
        expect(derive('slug', 'Hello World')).toBe('hello-world');
        expect(derive('copy', 'Hello World')).toBe('Hello World');
        expect(derive('lowercase', 'Hello World')).toBe('hello world');
        expect(derive('copy', 42)).toBe('42');
        expect(derive('slug', null)).toBe('');
    });
});
