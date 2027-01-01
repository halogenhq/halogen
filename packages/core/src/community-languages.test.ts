import { readdirSync, readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import english from '../lang/en.json';
import reviewers from '../../../lang/reviewers.json';

type Translation = string | Record<string, string>;

const root = new URL('../../../', import.meta.url);
const read = (path: string): Record<string, Translation> => JSON.parse(readFileSync(new URL(path, root), 'utf8'));

const files = readdirSync(new URL('lang/', root)).filter((file) => file !== 'reviewers.json');

// Every English text that a panel or an official plugin shows, and whether it has a form for each count.
const texts = new Map<string, boolean>();
for (const [key, text] of Object.entries<string>(english)) {
    const isPlural = /\.(one|other)$/.test(key) && key.replace(/\.one$/, '.other') in english;
    if (!key.endsWith('.one')) {
        texts.set(text, isPlural || texts.get(text) === true);
    }
}
const plugins = readdirSync(new URL('plugins/', root), { recursive: true, encoding: 'utf8' });
for (const path of plugins.filter((file) => /^[^/]+\/[^/]+\/lang\/vi\.json$/.test(file))) {
    for (const [text, translation] of Object.entries(read(`plugins/${path}`))) {
        texts.set(text, typeof translation === 'object' || texts.get(text) === true);
    }
}

const placeholders = (text: string): string[] => [...new Set(text.match(/:[a-z_]+/gi))].sort();

// What is wrong with a translation of `text` into `locale`.
function problemsOf(text: string, translation: Translation, locale: string): string[] {
    const rules = new Intl.PluralRules(locale);
    const categories = [...rules.resolvedOptions().pluralCategories].sort();
    if (!texts.has(text)) {
        return ['Halogen has no such text'];
    }
    if (texts.get(text) !== (typeof translation === 'object')) {
        return [texts.get(text) ? `needs the forms ${categories.join(', ')}` : 'has no plural forms'];
    }
    if (typeof translation === 'object') {
        // The form of a single number may write it out, as in "1 second".
        const numbers = Array.from({ length: 101 }, (_, count) => rules.select(count));
        const isOfOneNumber = (form: string) => numbers.filter((category) => category === form).length === 1;
        return [
            ...(Object.keys(translation).sort().join() === categories.join()
                ? []
                : [`needs the forms ${categories.join(', ')}`]),
            ...Object.entries(translation).flatMap(([form, words]) =>
                wordsProblems(text, words, isOfOneNumber(form) ? ':count' : undefined).map(
                    (problem) => `${form}: ${problem}`,
                ),
            ),
        ];
    }
    const segments = translation.split('|');
    const count = text.includes('|') && categories.includes('one') ? 2 : 1;
    return segments.length === count
        ? wordsProblems(text, translation)
        : [`needs ${count} ${count === 1 ? 'form' : 'forms, with | between them'}`];
}

function wordsProblems(text: string, words: string, optional?: string): string[] {
    const needed = placeholders(text).filter((name) => name !== optional || words.includes(name));
    return [
        ...(words.trim() === '' ? ['is empty'] : []),
        ...(placeholders(words).join() === needed.join() ? [] : [`needs ${needed.join(', ') || 'no placeholder'}`]),
    ];
}

describe("the community's languages", () => {
    it.each(files)('%s translates texts that exist and keeps their placeholders and forms', (file) => {
        const locale = file.replace('.json', '').replace('_', '-');
        const problems = Object.entries(read(`lang/${file}`)).flatMap(([text, translation]) =>
            problemsOf(text, translation, locale).map((problem) => `${JSON.stringify(text)} ${problem}`),
        );
        expect(problems).toEqual([]);
    });

    it('have a language for each list of reviewers', () => {
        expect(files).toEqual(expect.arrayContaining(Object.keys(reviewers).map((locale) => `${locale}.json`)));
    });

    it('fail on a lost placeholder, a lost form and a text that Halogen lacks', () => {
        expect(problemsOf('Remove :label', 'Quitar :etiqueta', 'es')).toEqual(['needs :label']);
        expect(problemsOf(':count records', { one: '1 registro', other: ':count registros' }, 'es')).toEqual([
            'needs the forms many, one, other',
        ]);
        // French counts zero with its `one`.
        expect(problemsOf('Last :count days', { one: 'Dernier jour', many: ':count', other: ':count' }, 'fr')).toEqual([
            'one: needs :count',
        ]);
        expect(problemsOf('Sav', 'Guardar', 'es')).toEqual(['Halogen has no such text']);
    });
});
