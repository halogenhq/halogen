// The Redirects plugin's asset module, which registers the component of its render hook, as its `AssetModule`'s
// manifest lists it. The plugin embeds this directory, as a plugin crate embeds its built bundle, and the panel serves
// it at `/vendor/redirects/`. Written by hand as a plain ES module, as the demo's own asset module is.
import { lazy } from 'react';
import { registerHalogenComponent } from '@halogenhq/react/registry';

registerHalogenComponent(
    'RedirectsNotice',
    lazy(() => import('./redirects-notice.js')),
);
