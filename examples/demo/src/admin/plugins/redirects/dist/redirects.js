// The Redirects plugin's asset module, which registers the custom elements of its render hooks, as its `AssetModule`'s
// manifest lists them, beside its stylesheet, `redirects.css`, which the page links after the panel's own. The plugin
// embeds this directory, as a plugin crate embeds its built bundle, and the panel serves it at `/vendor/redirects/`.
// Written by hand as a plain ES module that imports no framework, so that the plugin runs on whatever renderer draws
// the panel: the renderer loads an element's module the first time a page shows it.
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('RedirectsNotice', 'redirects-notice', () => import('./redirects-notice.js'));
registerHalogenElement('BrokenLinksNotice', 'broken-links-notice', () => import('./broken-links-notice.js'));
