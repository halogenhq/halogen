import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { defineConfig, type PlaywrightTestConfig } from '@playwright/test';

import { forge } from './forge';
import type { RendererOptions } from './support';

// Each renderer has its server and its projects, named after its ID. A scenario about one renderer's internals carries
// the renderer's tag, such as `@react`, and runs only in that renderer's projects.
export const renderers = ['react'];

// The Forge serves on a free port from 8001 up, never on 8000: the first renderer on E2E_PORT, the next on the port
// after. BASE_URL points the scenarios at a server already running instead, which must hold a fresh
// `migrate:fresh --seed` and write its stderr to SERVER_LOG.
const port = Number(process.env.E2E_PORT ?? 8001);
const server = process.env.BASE_URL;
// On `localhost` rather than an IP address, which WebAuthn refuses as a passkey's relying party: the panel's relying
// party is the host the browser is on.
export const baseURL = (index: number) => server ?? `http://localhost:${port + index}`;
// The Forge again, on the port after the renderers', with the run's own Node process to render its panel's pages
// (`INERTIA_SSR`), for `server-rendering.spec.ts` and the trace, where the implementation has server rendering. It serves
// the same seed, so the saved sessions hold.
export const ssrURL = server || !forge.rendersOnServer ? '' : `http://localhost:${port + renderers.length}`;
// The `log` mailer writes the emails, and so the links that `auth-pages.spec.ts` follows, to the server's stderr.
process.env.SERVER_LOG ??= join(tmpdir(), `halogen-browser-${port}.log`);

// The panel broadcasts its writes through a Reverb server of the run's own, which the Forge starts with its console's
// `reverb:start` 2000 ports above it, or on REVERB_PORT. The realtime scenarios need it, and a live list reloads on
// it rather than polls.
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

// WebKit's layout scenarios run in Playwright's Linux image, of the release installed here, which brings WebKit where
// the host installs Chromium alone. CI runs the whole suite inside it. Elsewhere `run-server` serves the image from
// Docker and WebKit's projects connect to it; it reaches the Forge on the host through that connection, and listens
// 1000 ports above the Forge, so that runs on different ports don't share it.
const inImage = !!process.env.CI;
const playwright = (createRequire(import.meta.url)('@playwright/test/package.json') as { version: string }).version;
const browserPort = port + 1000;
const image = inImage
    ? {}
    : {
          connectOptions: { wsEndpoint: `ws://127.0.0.1:${browserPort}/`, exposeNetwork: '<loopback>' },
      };

// The scenarios that change the seed for good, which run after every other.
const LAST = ['login-throttle.spec.ts', 'assistant-publish.spec.ts'];

// The scenarios that hold the layout, the focus and the joined controls to the rules in WebKit too.
const webkitLayout = ['reflow.spec.ts', 'focus-and-announcements.spec.ts', 'joined-controls.spec.ts'];

// The database that `migrate:fresh --seed` empties for the run, on an engine the Forge serves: the Rust Forge's build
// names its engine's feature, and the others serve all four. It comes from the environment, never from `.env`, so
// that a run can't empty the database the developer works in.
function database() {
    const url = process.env.DATABASE_URL;
    if (!url) throw new Error('Set DATABASE_URL to a database created for the run, such as postgres://127.0.0.1/e2e.');
    return forge.database(url);
}

// The Reverb server, a Forge for each renderer on a fresh seed, and the one whose pages its server renders, unless
// BASE_URL names one that already runs. Playwright starts them in this order, each once the one before answers.
export const servers: Extract<PlaywrightTestConfig['webServer'], unknown[]> = server
    ? []
    : [
          {
              command: `exec ${forge.console} reverb:start`,
              cwd: forge.app,
              port: reverbPort,
              env: {
                  ...reverb,
                  REVERB_SERVER_HOST: '127.0.0.1',
                  REVERB_SERVER_PORT: String(reverbPort),
                  ...database(),
                  ...forge.reverb,
                  PATH: '/usr/bin:/bin',
              },
              timeout: 60_000,
          },
          ...renderers.map((_, index) => ({
              command: `${forge.console} migrate:fresh --seed --force && ${forge.serve(port + index)} 2> "${process.env.SERVER_LOG}"`,
              cwd: forge.app,
              url: `${baseURL(index)}/admin/login`,
              // Without Node on its PATH, which proves that the host needs none. The seed's passwords hash with
              // bcrypt's fewest rounds, as Laravel's own tests hash them, so that a login takes milliseconds rather
              // than most of a second in a debug build: the login throttle's scenario makes its attempts within
              // the minute that the limit counts.
              env: {
                  ...reverb,
                  APP_URL: baseURL(index),
                  BCRYPT_ROUNDS: '4',
                  ...database(),
                  QUEUE_CONNECTION: 'sync',
                  PATH: '/usr/bin:/bin',
              },
              timeout: 180_000,
          })),
          ...(ssrURL
              ? [
                  {
                      command: `${forge.console} halogen:ssr && exec "${process.execPath}" bootstrap/ssr/app.js`,
                      cwd: forge.app,
                      url: 'http://127.0.0.1:13714/health',
                      env: { ...database(), PATH: '/usr/bin:/bin' },
                      timeout: 60_000,
                  },
                  {
                      command: forge.serve(port + renderers.length),
                      cwd: forge.app,
                      url: `${ssrURL}/admin/login`,
                      env: {
                          ...reverb,
                          APP_URL: ssrURL,
                          ...database(),
                          INERTIA_SSR: 'true',
                          QUEUE_CONNECTION: 'sync',
                          PATH: '/usr/bin:/bin',
                      },
                      timeout: 60_000,
                  },
                ]
              : []),
      ];

// A renderer's projects leave out the other renderers' tags and the scenarios that the Forge doesn't serve yet.
const excluded = (renderer: string) => [
    ...renderers.filter((other) => other !== renderer).map((other) => new RegExp(`@${other}\\b`)),
    ...forge.missing,
];

export default defineConfig<RendererOptions>({
    // The scenarios share one seed and count what they read, so they run one at a time.
    workers: 1,
    forbidOnly: !!process.env.CI,
    timeout: 120_000,
    // CI shards the suite, and the shards' blob reports merge into one HTML report, each test tagged with its language.
    reporter: process.env.CI ? [['blob'], ['github'], ['list']] : 'list',
    tag: process.env.E2E_TAG,
    use: { browserName: 'chromium', trace: 'retain-on-failure' },
    // Each renderer's setup, which logs the seeded staff in once and saves their sessions, under `.auth/`; then every
    // scenario in Chromium, apart from the trace, which `trace.config.ts` runs on a seed of its own; then the scenarios
    // of the pages that the server renders, on their own Forge; then the layout scenarios in the image's WebKit; and
    // last the setup's teardown, the scenarios that change the seed for good: the login throttle's, which leaves the
    // address over its limit, and the assistant's publish, which publishes the seed's ready posts. A selected project,
    // as a shard's, runs the setup and its teardown with it.
    projects: [
        ...renderers.flatMap((renderer, index) => [
            {
                name: `${renderer}-setup`,
                testMatch: 'staff.setup.ts',
                teardown: `${renderer}-teardown`,
                use: { renderer, baseURL: baseURL(index) },
            },
            {
                name: `${renderer}-teardown`,
                testMatch: LAST,
                grepInvert: excluded(renderer),
                use: { renderer, baseURL: baseURL(index) },
            },
        ]),
        ...renderers.map((renderer, index) => ({
            name: `${renderer}-chromium`,
            testMatch: '*.spec.ts',
            testIgnore: [...LAST, 'server-rendering.spec.ts', 'trace.spec.ts'],
            dependencies: [`${renderer}-setup`],
            grepInvert: excluded(renderer),
            use: { renderer, baseURL: baseURL(index) },
        })),
        ...(ssrURL
            ? renderers.map((renderer, index) => ({
                  name: `${renderer}-ssr-chromium`,
                  testMatch: 'server-rendering.spec.ts',
                  dependencies: [`${renderer}-setup`],
                  grepInvert: excluded(renderer),
                  use: { renderer, ssrURL, baseURL: baseURL(index) },
              }))
            : []),
        ...renderers.map((renderer, index) => ({
            name: `${renderer}-webkit`,
            testMatch: webkitLayout,
            dependencies: [`${renderer}-setup`],
            grepInvert: excluded(renderer),
            use: { renderer, browserName: 'webkit' as const, baseURL: baseURL(index), ...image },
        })),
    ],
    webServer: [
        ...servers,
        ...(inImage
            ? []
            : [
                  {
                      command:
                          `docker run --rm --init -p 127.0.0.1:${browserPort}:3000 --user pwuser ` +
                          `--workdir /home/pwuser mcr.microsoft.com/playwright:v${playwright}-noble ` +
                          `npx -y playwright@${playwright} run-server --port 3000 --host 0.0.0.0`,
                      url: `http://127.0.0.1:${browserPort}/`,
                      reuseExistingServer: true,
                      // Docker passes the signal on to the server, so the container stops with the run.
                      gracefulShutdown: { signal: 'SIGTERM' as const, timeout: 10_000 },
                      // The first run pulls the image.
                      timeout: 600_000,
                  },
              ]),
    ],
});
