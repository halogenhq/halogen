// A host's asset module, which imports the shared modules by their bare specifiers.
import { registerHalogenPage } from '@halogenhq/core/registry';
import { draw } from '@halogenhq/fixture';

registerHalogenPage('Reports', () => Promise.resolve({ default: draw }));
