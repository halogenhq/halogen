// The Maps plugin's asset module, which the plugin embeds and the panel serves at `/vendor/maps-panel/`. It imports no
// framework, so its elements run on whatever renderer draws the panel.
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('MapsPicker', 'maps-picker', () => import('./maps-picker.js'));
registerHalogenElement('MapsEntry', 'maps-entry', () => import('./maps-entry.js'));
