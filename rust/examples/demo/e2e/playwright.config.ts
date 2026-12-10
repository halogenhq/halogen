import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

import { defineConfig } from '@playwright/test';

/**
 * The renderers that the panel runs on. Each has its projects, named by its ID, its server and its own screenshot
 * baselines, under `__screenshots__/{projectName}/`. A scenario about one renderer's internals carries the renderer's
 * tag, such as `@react`, and runs only in that renderer's projects.
 */
const renderers = ['react'];

// The demo serves on a free port from 8001 up, never on 8000: the first renderer on E2E_PORT, the next on the port
// after. BASE_URL points the scenarios at a server already running instead, which must hold a fresh
// `migrate:fresh --seed` and write its stderr to SERVER_LOG.
const port = Number(process.env.E2E_PORT ?? 8001);
const server = process.env.BASE_URL;
// On `localhost` rather than an IP address, which WebAuthn refuses as a passkey's relying party: the panel's relying
// party is the host the browser is on.
const baseURL = (index: number) => server ?? `http://localhost:${port + index}`;
// The `log` mailer writes the emails, and so the links that `auth-pages.spec.ts` follows, to the server's stderr.
process.env.SERVER_LOG ??= join(tmpdir(), `halogen-demo-e2e-${port}.log`);
const target = process.env.CARGO_TARGET_DIR ?? fileURLToPath(new URL('../../../target', import.meta.url));
const demo = join(target, 'debug/halogen-demo');

// The panel broadcasts its writes through a Reverb server of the run's own, which the demo starts with laravel-rust's
// `reverb:start` 2000 ports above it, or on REVERB_PORT. The realtime scenarios need it; the lists that poll keep
// polling beside it.
const reverbPort = Number(process.env.REVERB_PORT ?? port + 2000);
const reverb = {
    BROADCAST_CONNECTION: 'reverb',
    REVERB_APP_ID: 'the-forge',
    REVERB_APP_KEY: 'the-forge-key',
    REVERB_APP_SECRET: 'the-forge-secret',
    REVERB_HOST: '127.0.0.1',
    REVERB_PORT: String(reverbPort),
    REVERB_SCHEME: 'http',
};

// Rendering differs between operating systems, so the screenshots come from one browser wherever the suite runs:
// Playwright's Linux image, of the release installed here, which `run-server` serves from Docker. The visual scenarios
// connect to it, and it reaches the demo on the host through that connection. It listens 1000 ports above the demo, so
// that runs on different ports don't share it. The baselines are its arm64 build's, which an Apple silicon Mac and
// CI's arm64 runner both run natively; rendering differs between CPUs too.
const playwright = (createRequire(import.meta.url)('@playwright/test/package.json') as { version: string }).version;
const browserPort = port + 1000;

/**
 * The database that `migrate:fresh --seed` empties for the run, on the engine the demo was built for: Postgres by
 * default, MySQL and MariaDB with the `mysql` feature, SQLite with `sqlite` (README, "Runs on"). It comes from the
 * environment, never from `.env`, so that a run can't empty the database the developer works in.
 */
function database(): string {
    const url = process.env.DATABASE_URL;
    if (!url) throw new Error('Set DATABASE_URL to a database created for the run, such as postgres://127.0.0.1/e2e.');
    return url;
}

/** The tags of the renderers other than `renderer`, whose scenarios its projects leave out. */
const others = (renderer: string) =>
    renderers.filter((other) => other !== renderer).map((other) => new RegExp(`@${other}\\b`));

export default defineConfig({
    // The scenarios share one seed and count what they read, so they run one at a time, and the screenshots, which
    // come first, see the seed before any scenario writes to it.
    workers: 1,
    forbidOnly: !!process.env.CI,
    timeout: 120_000,
    reporter: process.env.CI ? [['github'], ['list']] : 'list',
    snapshotPathTemplate: '{testDir}/__screenshots__/{projectName}/{testFilePath}/{arg}{ext}',
    use: { browserName: 'chromium', trace: 'retain-on-failure' },
    projects: [
        ...renderers.map((renderer, index) => ({
            name: renderer,
            testMatch: 'visual.spec.ts',
            grepInvert: others(renderer),
            use: {
                baseURL: baseURL(index),
                connectOptions: { wsEndpoint: `ws://127.0.0.1:${browserPort}/`, exposeNetwork: '<loopback>' },
            },
        })),
        ...renderers.map((renderer, index) => ({
            name: renderer,
            testMatch: '*.spec.ts',
            testIgnore: 'visual.spec.ts',
            grepInvert: others(renderer),
            use: { baseURL: baseURL(index) },
        })),
    ],
    webServer: [
        ...(server
            ? []
            : [
                  {
                      command: `exec "${demo}" reverb:start`,
                      cwd: '..',
                      port: reverbPort,
                      env: {
                          ...reverb,
                          REVERB_SERVER_HOST: '127.0.0.1',
                          REVERB_SERVER_PORT: String(reverbPort),
                          DATABASE_URL: database(),
                          PATH: '/usr/bin:/bin',
                      },
                      timeout: 60_000,
                  },
              ]),
        ...(server
            ? []
            : renderers.map((_, index) => ({
                  command: `"${demo}" migrate:fresh --seed --force && exec "${demo}" serve --port ${port + index} 2> "${process.env.SERVER_LOG}"`,
                  // The demo's directory, for its `.env`.
                  cwd: '..',
                  url: `${baseURL(index)}/admin/login`,
                  // Without Node on its PATH, which proves that the host needs none. The seed's passwords hash with
                  // bcrypt's fewest rounds, as Laravel's own tests hash them, so that a login takes milliseconds rather
                  // than most of a second in a debug build: the login throttle's scenario makes its attempts within
                  // the seconds before the limit gives one back.
                  env: {
                      ...reverb,
                      APP_URL: baseURL(index),
                      BCRYPT_ROUNDS: '4',
                      DATABASE_URL: database(),
                      QUEUE_CONNECTION: 'sync',
                      PATH: '/usr/bin:/bin',
                  },
                  timeout: 180_000,
              }))),
        {
            command:
                `docker run --rm --init -p 127.0.0.1:${browserPort}:3000 --user pwuser ` +
                `--workdir /home/pwuser mcr.microsoft.com/playwright:v${playwright}-noble ` +
                `npx -y playwright@${playwright} run-server --port 3000 --host 0.0.0.0`,
            url: `http://127.0.0.1:${browserPort}/`,
            reuseExistingServer: true,
            // Docker passes the signal on to the server, so the container stops with the run.
            gracefulShutdown: { signal: 'SIGTERM', timeout: 10_000 },
            // The first run pulls the image.
            timeout: 600_000,
        },
    ],
});
