import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

// The Forge of each language, from which HALOGEN_LANGUAGE picks the one that the suite runs against, `rust` by default.
// Each serves the same domain from the same deterministic seed, so the scenarios are the same.
interface Forge {
    app: string;
    // The console, as a shell runs it in the app's directory.
    console: string;
    // What serves the Forge on `port` once its database holds the seed.
    serve: (port: number) => string;
    // The environment that names the run's database.
    database: (url: string) => Record<string, string>;
    // What Reverb needs besides, as it starts.
    reverb: Record<string, string>;
    // Whether it renders the panel's pages with Node.
    rendersOnServer: boolean;
    overrides: string;
    missing: RegExp[];
    // Whether it runs the Operations plugin.
    hasOperations: boolean;
}

const compiled = (binary: string) => ({
    console: `"${binary}"`,
    serve: (port: number) => `exec "${binary}" serve --port ${port}`,
    database: (url: string) => ({ DATABASE_URL: url }),
    reverb: {},
    rendersOnServer: true,
});

// The PHP that is on the PATH here, since the servers run without it. Only a run that starts the PHP Forge asks.
const php = () => execFileSync('php', ['-r', 'echo PHP_BINARY;'], { encoding: 'utf8' });

const forges: Record<string, Forge> = {
    rust: {
        // The console runs in the app's directory, where it reads its .env.
        app: fileURLToPath(new URL('../../rust/examples/demo', import.meta.url)),
        ...compiled(
            join(
                process.env.CARGO_TARGET_DIR ?? fileURLToPath(new URL('../../rust/target', import.meta.url)),
                'debug/halogen-demo',
            ),
        ),
        // Its wording of the panel's messages.
        overrides: 'resources/lang/overrides',
        missing: [],
        hasOperations: true,
    },
    go: {
        app: fileURLToPath(new URL('../../go/examples/demo', import.meta.url)),
        // `go build` names the binary after the module.
        ...compiled(fileURLToPath(new URL('../../go/examples/demo/demo', import.meta.url))),
        overrides: 'resources/lang/overrides',
        // The scenarios that wait for Go. A pattern reads the project, the file, the run's E2E_TAG and then the title.
        missing: [],
        hasOperations: true,
    },
    php: {
        app: fileURLToPath(new URL('../../php/examples/demo', import.meta.url)),
        get console() {
            return `"${php()}" artisan`;
        },
        // PHP's own server with Laravel's router script, as `artisan serve` starts it, which takes neither PHP's settings
        // nor this environment. A page asks for several things at once, each of which holds a worker, and PHP's limit of
        // 30 seconds would end a slow one on a busy machine. Under debug each request would check the whole panel again.
        serve: (port) =>
            'cd public && PHP_CLI_SERVER_WORKERS=8 APP_DEBUG=false LOG_CHANNEL=stderr ' +
            `exec "${php()}" -d max_execution_time=300 -d upload_max_filesize=16M -d post_max_size=17M ` +
            `-S localhost:${port} ../vendor/laravel/framework/src/Illuminate/Foundation/resources/server.php`,
        database: (url) => ({
            DB_CONNECTION: { postgres: 'pgsql', postgresql: 'pgsql' }[url.split(':')[0]] ?? url.split(':')[0],
            DB_URL: url,
        }),
        // It polls the cache for a restart, and ends where the seed has just dropped the cache's table.
        reverb: { CACHE_STORE: 'array' },
        rendersOnServer: false,
        overrides: 'resources/messages',
        // It renders no page on the server, and runs none of the official plugins but Redirects.
        missing: [/server-rendering\.spec/, /roles\.spec/],
        hasOperations: false,
    },
};

const language = process.env.HALOGEN_LANGUAGE ?? 'rust';
if (!(language in forges)) {
    throw new Error(
        `HALOGEN_LANGUAGE is ${language}, which has no Forge: use one of ${Object.keys(forges).join(', ')}.`,
    );
}

export const forge = Object.assign(forges[language], { language });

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
