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
        catalogs: fileURLToPath(new URL('../../rust/examples/demo/resources/lang', import.meta.url)),
        missing: [] as RegExp[],
    },
    go: {
        app: fileURLToPath(new URL('../../go/examples/demo', import.meta.url)),
        // `go build` names the binary after the module.
        console: fileURLToPath(new URL('../../go/examples/demo/demo', import.meta.url)),
        catalogs: fileURLToPath(new URL('../../go/examples/demo/resources/lang', import.meta.url)),
        // The scenarios that wait for Go. A pattern reads the project, the file, the run's E2E_TAG and then the title.
        missing: [] as RegExp[],
    },
};

const name = (process.env.HALOGEN_BACKEND ?? 'rust') as keyof typeof backends;
if (!(name in backends)) {
    throw new Error(`HALOGEN_BACKEND is ${name}, which has no Forge: use one of ${Object.keys(backends).join(', ')}.`);
}

export const backend = { name, ...backends[name] };

const core = fileURLToPath(new URL('../../packages/core/lang', import.meta.url));

// The panel's interface messages in the requested language, with The Forge's own wording.
export function catalog(locale: string): Record<string, string> {
    const messages = JSON.parse(readFileSync(join(core, `${locale}.json`), 'utf8'));
    const overrides = JSON.parse(readFileSync(join(backend.catalogs, 'overrides', `${locale}.json`), 'utf8'));
    return { ...messages, ...overrides };
}

// The Forge's own words in `locale`, its newsroom catalog, as its staff panel shows them.
export function newsroom(locale: string): Record<string, string> {
    return JSON.parse(readFileSync(join(backend.catalogs, 'newsroom', `${locale}.json`), 'utf8'));
}

// The Forge's records catalog in `locale`: the names that its records' values show, such as a staff member's role.
export function recordWords(locale: string): Record<string, string> {
    return JSON.parse(readFileSync(join(backend.catalogs, 'records', `${locale}.json`), 'utf8'));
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
