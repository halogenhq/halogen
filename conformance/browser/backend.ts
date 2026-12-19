import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

// The Forge that the suite runs against, chosen by HALOGEN_BACKEND (`rust` by default). Both serve the same domain
// from the same deterministic seed, so the scenarios are the same.
const backends = {
    rust: {
        // The console runs in the app's directory, where it reads its .env.
        app: fileURLToPath(new URL('../../rust/examples/demo', import.meta.url)),
        console: join(
            process.env.CARGO_TARGET_DIR ?? fileURLToPath(new URL('../../rust/target', import.meta.url)),
            'debug/halogen-demo',
        ),
        catalogs: fileURLToPath(new URL('../../rust/examples/demo/resources/lang/halogen', import.meta.url)),
        missing: [] as RegExp[],
    },
    go: {
        app: fileURLToPath(new URL('../../go/examples/demo', import.meta.url)),
        // `go build` names the binary after the module.
        console: fileURLToPath(new URL('../../go/examples/demo/demo', import.meta.url)),
        catalogs: fileURLToPath(new URL('../../go/examples/demo/resources/lang/halogen', import.meta.url)),
        // The scenarios that wait for Go. A pattern reads the project, the file, the run's E2E_TAG and then the title.
        missing: [] as RegExp[],
    },
};

const name = (process.env.HALOGEN_BACKEND ?? 'rust') as keyof typeof backends;
if (!(name in backends)) {
    throw new Error(`HALOGEN_BACKEND is ${name}, which has no Forge: use one of ${Object.keys(backends).join(', ')}.`);
}

export const backend = { name, ...backends[name] };

// The Forge's translation of Halogen's messages into `locale`, as its panel shows them.
export function catalog(locale: string): Record<string, string> {
    return JSON.parse(readFileSync(join(backend.catalogs, `${locale}.json`), 'utf8'));
}

// The Forge's own words in `locale`, its newsroom catalog, as its staff panel shows them.
export function newsroom(locale: string): Record<string, string> {
    return JSON.parse(readFileSync(join(backend.catalogs, '..', 'newsroom', `${locale}.json`), 'utf8'));
}

// What the Forge's translation into `locale` calls `column`, as a field or a column that sets no label of its own
// shows it: the attribute map's name, its first letter in upper case.
export function columnName(locale: string, column: string): string {
    const name = catalog(locale)[`validation.attributes.${column}`] ?? column.replaceAll('_', ' ');
    return name.charAt(0).toUpperCase() + name.slice(1);
}

// The Forge's records catalog in `locale`: the names that its records' values show, such as a staff member's role.
export function recordWords(locale: string): Record<string, string> {
    return JSON.parse(readFileSync(join(backend.catalogs, '..', 'records', `${locale}.json`), 'utf8'));
}

const english = fileURLToPath(new URL('../../packages/core/lang/en.json', import.meta.url));

// Every message of Halogen's in `locale`: the Forge's translation over Halogen's English, which a message that the
// translation leaves out falls back to, as the panel's catalog does.
export function words(locale: string): Record<string, string> {
    const halogen = JSON.parse(readFileSync(english, 'utf8')) as Record<string, string>;
    return locale === 'en' ? halogen : { ...halogen, ...catalog(locale) };
}

// A message with its `:name` places filled.
export function fill(message: string, values: Record<string, string | number>): string {
    return message.replace(/:(\w+)/g, (place, name: string) => (name in values ? String(values[name]) : place));
}
