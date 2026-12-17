// The Tags plugin's asset module, which the plugin embeds and the panel serves at `/vendor/halogen-tags/`. A plain ES
// module that imports no framework, so that the field runs on whatever renderer draws the panel.
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('SpatieTagsInput', 'spatie-tags-input', () => import('./spatie-tags-input.js'));
