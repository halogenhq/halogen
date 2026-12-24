import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';

// The folder of lucide's icons, one module each, which `src/lib/lucide-icons.ts` loads by name.
export const lucideIcons = join(
    dirname(createRequire(import.meta.url).resolve('@lucide/vue/package.json')),
    'dist/esm/icons',
);
