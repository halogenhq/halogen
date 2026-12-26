import { describe, expect, it } from 'vitest';
import brandIcons from '../../../conformance/vectors/brand-icons.json';
import { derive, derivedFrom, initials, slug } from './derive';

describe('slug', () => {
    // The cases that the server's slugs are tested on, with the `-` separator.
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

    it("writes what a rule of any script's lowercase letters and digits between single dashes takes", () => {
        for (const text of [
            'Ngôn ngữ lập trình',
            'سلام دنیا',
            'Ünïcode Straße',
            'ラーメン の 店',
            'हिन्दी भाषा',
            'Rust -- 2026',
        ]) {
            expect(slug(text)).toMatch(/^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$/u);
        }
        expect(slug('Ngôn ngữ lập trình')).toBe('ngôn-ngữ-lập-trình');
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

    it('uppercases, and trims as the server trims', () => {
        expect(derive('uppercase', 'rust')).toBe('RUST');
        expect(derive('trim', '\u0085 Rust \u3000')).toBe('Rust');
    });

    it('fills a template from the form values, with no value as empty text and a doubled brace as one', () => {
        const using = { template: '{first_name} {last_name} {{team}}' };
        expect(derive(using, null, { first_name: 'Ada', last_name: null })).toBe('Ada  {team}');
        expect(derivedFrom({ field: 'first_name', using })).toEqual(['first_name', 'last_name']);
        expect(derivedFrom({ field: 'title', using: 'slug' })).toEqual(['title']);
    });
});

describe('initials', () => {
    it.each([
        ['Ann Lee', 'AL'],
        ['ann', 'A'],
        ['  Nguyễn  Thị\u3000Minh Khai ', 'NT'],
        ['', ''],
    ])('reads %j as %j', (name, expected) => {
        expect(initials(name)).toBe(expected);
    });

    it("gives a brand's mark the initials that its tab's icon has", () => {
        for (const { brandName, initials: expected } of brandIcons.cases) {
            expect(initials(brandName), brandName).toBe(expected);
        }
    });
});
