import { defineConfig } from '@playwright/test';

// The reports of one round come from checkouts in two places, as only some of its jobs run in a container.
export default defineConfig({
    testDir: '.',
    reporter: [['html', { open: 'never', outputFolder: '../../playwright-report' }]],
});
