import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('PackingLine', () => import('./halogen/components/packing-line.svelte'));
