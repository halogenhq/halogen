// A host's asset module as Vite builds it, which imports the shared modules by their bare specifiers and its chunks,
// named by their content hashes, by relative paths.
import { registerHalogenPage } from '@halogenhq/core/registry';
import { label } from './shared-B1x2.js';

registerHalogenPage('Reports', () => import('./reports-C3y4.js'));

export { label };
