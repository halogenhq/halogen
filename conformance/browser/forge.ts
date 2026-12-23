import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

// The Forge of each language, from which HALOGEN_LANGUAGE picks the one that the suite runs against, `rust` by default.
// Each serves the same domain from the same deterministic seed, so the scenarios are the same.
const forges = {
    rust: {
        // The console runs in the app's directory, where it reads its .env.
        app: fileURLToPath(new URL('../../rust/examples/demo', import.meta.url)),
        console: join(
            process.env.CARGO_TARGET_DIR ?? fileURLToPath(new URL('../../rust/target', import.meta.url)),
            'debug/halogen-demo',
        ),
        // Its wording of the panel's messages.
        overrides: 'resources/lang/overrides',
        missing: [] as RegExp[],
    },
    go: {
        app: fileURLToPath(new URL('../../go/examples/demo', import.meta.url)),
        // `go build` names the binary after the module.
        console: fileURLToPath(new URL('../../go/examples/demo/demo', import.meta.url)),
        overrides: 'resources/lang/overrides',
        // The scenarios that wait for Go. A pattern reads the project, the file, the run's E2E_TAG and then the title.
        missing: [] as RegExp[],
    },
    php: {
        app: fileURLToPath(new URL('../../php/examples/demo', import.meta.url)),
        console: fileURLToPath(new URL('../../php/examples/demo/artisan', import.meta.url)),
        overrides: 'resources/messages',
        missing: [] as RegExp[],
    },
};

const language = (process.env.HALOGEN_LANGUAGE ?? 'rust') as keyof typeof forges;
if (!(language in forges)) {
    throw new Error(
        `HALOGEN_LANGUAGE is ${language}, which has no Forge: use one of ${Object.keys(forges).join(', ')}.`,
    );
}

export const forge = { language, ...forges[language] };

const core = fileURLToPath(new URL('../../packages/core/lang', import.meta.url));

// The panel's interface messages in `locale`, with The Forge's own wording.
export function catalog(locale: string): Record<string, string> {
    const messages = JSON.parse(readFileSync(join(core, `${locale}.json`), 'utf8'));
    const overrides = JSON.parse(readFileSync(join(forge.app, forge.overrides, `${locale}.json`), 'utf8'));
    return { ...messages, ...overrides };
}

// The Forge's own words, written in English, as `locale` reads them from its `lang` file.
export function translated(locale: string, text: string): string {
    if (locale === 'en') return text;
    const words = JSON.parse(readFileSync(join(forge.app, 'lang', `${locale}.json`), 'utf8'))[text];
    if (words === undefined) throw new Error(`The Forge's \`${locale}\` words lack "${text}".`);
    // A counted text holds its plural forms. Vietnamese has `other` alone.
    return typeof words === 'string' ? words : words.other;
}

// The panel falls back to English for any missing keys, including plural forms.
export function words(locale: string): Record<string, string> {
    const english = catalog('en');
    return locale === 'en' ? english : { ...english, ...catalog(locale) };
}

// A message with its `:name` places filled.
export function fill(message: string, values: Record<string, string | number>): string {
    return message.replace(/:(\w+)/g, (place, name: string) => (name in values ? String(values[name]) : place));
}
