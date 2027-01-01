// The plugin's asset module, which the panel serves at `/vendor/media-library-panel/`, since Spatie's media library
// serves its own at `/vendor/media-library/`.
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('MediaUpload', 'media-library-upload', () => import('./media-upload.js'));
registerHalogenElement('MediaTexts', 'media-library-texts', () => import('./media-texts.js'));
