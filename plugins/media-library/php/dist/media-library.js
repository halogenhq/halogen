// The Media library plugin's asset module, which the plugin embeds with the files it imports, and which the panel
// serves at `/vendor/media-library-panel/`, since Spatie's media library serves its own at `/vendor/media-library/`.
// A plain ES module that imports no framework, so that the plugin runs on whatever renderer draws the panel, which
// loads each element's module the first time a page shows it.
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('MediaUpload', 'media-library-upload', () => import('./media-upload.js'));
registerHalogenElement('MediaThumbnails', 'media-library-thumbnails', () => import('./media-thumbnails.js'));
