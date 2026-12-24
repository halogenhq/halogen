import { defineConfig } from '@playwright/test';

// The suite's own config needs a database to load.
export default defineConfig({
    testDir: '.',
    reporter: [['html', { open: 'never', outputFolder: '../../playwright-report' }]],
});
