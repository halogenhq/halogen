import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

// The folder of lucide's icons, one component each, which `src/lib/lucide-icons.ts` loads by name.
export const lucideIcons = join(dirname(fileURLToPath(import.meta.resolve('@lucide/svelte'))), 'icons');
