// The Headline notice plugin's asset module, which registers the custom element of its render hook, as its
// `AssetModule`'s manifest lists it, beside its stylesheet, `headline-notice.css`, which the page links after the
// panel's own. The crate embeds this directory, which it publishes, and the panel serves it at
// `/vendor/headline-notice/`. Written by hand as a plain ES module that imports no framework, so that the plugin runs on
// whatever renderer draws the panel: the renderer loads the element's module the first time a page shows it.
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('HeadlineNotice', 'headline-notice', () => import('./banner.js'));
