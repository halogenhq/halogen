import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

/**
 * The Forge that the suite runs against, in each backend's language, chosen by `HALOGEN_BACKEND`: `rust`, the default,
 * or `go`. Each serves the same domain from the same deterministic seed, so the scenarios are the same.
 */
const backends = {
    rust: {
        /** The app's directory, which its console runs in for its `.env`. */
        app: fileURLToPath(new URL('../../rust/examples/demo', import.meta.url)),
        /** The app's console, which empties and seeds its database, serves it and starts its Reverb server. */
        console: join(
            process.env.CARGO_TARGET_DIR ?? fileURLToPath(new URL('../../rust/target', import.meta.url)),
            'debug/halogen-demo',
        ),
        /** The directory of the app's translations of Halogen's messages, by locale. */
        catalogs: fileURLToPath(new URL('../../rust/examples/demo/resources/lang/halogen', import.meta.url)),
    },
    go: {
        app: fileURLToPath(new URL('../../go/examples/demo', import.meta.url)),
        /** The binary that `go build` writes in the app's directory, named after its module. */
        console: fileURLToPath(new URL('../../go/examples/demo/demo', import.meta.url)),
        catalogs: fileURLToPath(new URL('../../go/examples/demo/resources/lang/halogen', import.meta.url)),
    },
};

const name = process.env.HALOGEN_BACKEND ?? 'rust';
if (!(name in backends)) {
    throw new Error(`HALOGEN_BACKEND is ${name}, which has no Forge: use one of ${Object.keys(backends).join(', ')}.`);
}

export const backend = backends[name as keyof typeof backends];

/** The Forge's translation of Halogen's messages into `locale`, as its panel shows them. */
export function catalog(locale: string): Record<string, string> {
    return JSON.parse(readFileSync(join(backend.catalogs, `${locale}.json`), 'utf8'));
}
