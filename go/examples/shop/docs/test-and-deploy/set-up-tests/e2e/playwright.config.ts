//#region test-and-deploy/set-up-tests/browser-tests-2
import { defineConfig } from '@playwright/test';

const port = Number(process.env.E2E_PORT);
if (!Number.isInteger(port) || port < 8001 || port > 65535) {
    throw new Error('Set E2E_PORT to a free port from 8001 to 65535.');
}
const database = process.env.E2E_DATABASE_URL;
if (!database) throw new Error('Set E2E_DATABASE_URL to the seeded test database.');
const baseURL = `http://127.0.0.1:${port}`;

export default defineConfig({
    workers: 1,
    use: { baseURL, browserName: 'chromium', trace: 'retain-on-failure' },
    webServer: {
        cwd: process.cwd(),
        command: `exec ./shop-e2e serve --host 127.0.0.1 --port ${port}`,
        env: { APP_URL: baseURL, DATABASE_URL: database, QUEUE_CONNECTION: 'sync' },
        url: `${baseURL}/admin/login`,
        timeout: 120_000,
    },
});
//#endregion test-and-deploy/set-up-tests/browser-tests-2
