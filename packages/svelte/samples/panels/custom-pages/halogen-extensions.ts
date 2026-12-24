import { registerHalogenPage } from '@halogenhq/core/registry';

registerHalogenPage('ScanToShip', () => import('./halogen/pages/scan-to-ship.svelte'));
