// The Redirects plugin's asset module, which registers the custom element of its render hook, as its `AssetModule`'s
// manifest lists it. The plugin embeds this directory, as a plugin crate embeds its built bundle, and the panel serves
// it at `/vendor/redirects/`. Written by hand as a plain ES module that imports no framework, so that the plugin runs
// on whatever renderer draws the panel: the renderer loads the element's module the first time a page shows it.
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('RedirectsNotice', 'redirects-notice', () => import('./redirects-notice.js'));
