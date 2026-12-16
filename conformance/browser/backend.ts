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
        // P54's AI access with its OAuth consent and P55's MCP server come to Go with wave G12, and T70.55 empties this
        // list. A pattern reads the project, the file, the run's E2E_TAG and then the title.
        missing: [
            /^\S+ ai-access\.spec\.ts /,
            /^\S+ mcp\.spec\.ts /,
            /^\S+ oauth-consent\.spec\.ts /,
            /^\S+ form-layout\.spec\.ts (?:@\S+ )*the profile's AI access is one card/,
        ],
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
