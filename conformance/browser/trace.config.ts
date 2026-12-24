// The trace alone: what each page of `trace.spec.ts` loads and what an interaction costs, in Chromium at a desk's
// width. It has a run and a fresh seed of its own, since the scenarios write to theirs, and needs no Docker.
import { defineConfig } from '@playwright/test';

import { baseURL, renderer, servers, ssrURL } from './playwright.config';
import type { RendererOptions } from './support';

export default defineConfig<RendererOptions>({
    workers: 1,
    forbidOnly: !!process.env.CI,
    timeout: 240_000,
    reporter: process.env.CI ? [['github'], ['list'], ['./trace-report.ts']] : [['list'], ['./trace-report.ts']],
    // Playwright's own trace records the page as it runs, which the milliseconds would include.
    use: { browserName: 'chromium', viewport: { width: 1440, height: 900 }, trace: 'off', renderer, baseURL },
    projects: [
        { name: `${renderer}-setup`, testMatch: 'staff.setup.ts' },
        {
            name: `${renderer}-trace`,
            testMatch: 'trace.spec.ts',
            dependencies: [`${renderer}-setup`],
            use: { ssrURL },
        },
    ],
    webServer: servers,
});
