// The Email texts plugin's asset module, which the plugin embeds and the panel serves at `/vendor/email-texts-panel/`.
// It imports no framework, so its element runs on whatever renderer draws the panel.
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('EmailTextsPreview', 'email-texts-preview', () => import('./email-texts-preview.js'));
