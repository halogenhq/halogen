import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

import { defineConfig } from '@playwright/test';

// The demo serves on a free port from 8001 up, never on 8000. BASE_URL points the scenarios at a server already
// running instead, which must hold a fresh `migrate:fresh --seed` and write its stderr to SERVER_LOG.
const port = Number(process.env.E2E_PORT ?? 8001);
const server = process.env.BASE_URL;
const baseURL = server ?? `http://127.0.0.1:${port}`;
// The `log` mailer writes the emails, and so the links that `auth-pages.spec.ts` follows, to the server's stderr.
process.env.SERVER_LOG ??= join(tmpdir(), `halogen-demo-e2e-${port}.log`);
const target = process.env.CARGO_TARGET_DIR ?? fileURLToPath(new URL('../../../target', import.meta.url));
const demo = join(target, 'debug/halogen-demo');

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

export default defineConfig({
    testMatch: '*.spec.ts',
    // The scenarios share one seed and count what they read, so they run one at a time.
    workers: 1,
    forbidOnly: !!process.env.CI,
    timeout: 120_000,
    reporter: process.env.CI ? [['github'], ['list']] : 'list',
    use: { baseURL, browserName: 'chromium', trace: 'retain-on-failure' },
    webServer: server
        ? undefined
        : {
              command: `"${demo}" migrate:fresh --seed --force && exec "${demo}" serve --port ${port} 2> "${process.env.SERVER_LOG}"`,
              // The demo's directory, for its `.env`.
              cwd: '..',
              url: `${baseURL}/admin/login`,
              // Without Node on its PATH, which proves that the host needs none.
              env: { APP_URL: baseURL, DATABASE_URL: database(), QUEUE_CONNECTION: 'sync', PATH: '/usr/bin:/bin' },
              timeout: 180_000,
          },
});
