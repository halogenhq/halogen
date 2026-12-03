// The demo's asset module (`Panel::asset_module`), which registers its components and pages with the panel. It is
// written by hand as a plain ES module, so that the demo runs without Node; a host with a build writes it in
// TypeScript, typed by the `.gen.ts` files that `cargo test` exports to `resources/js/halogen`, and builds it with the
// panel's modules left external. The page's import map resolves `react` and `@halogenhq/react/registry` to the
// panel's own copies.
import { lazy } from 'react';
import { registerHalogenComponent, registerHalogenPage } from '@halogenhq/react/registry';

const location = () => import('./halogen/location.js');

registerHalogenComponent(
    'MapPicker',
    lazy(() => import('./halogen/map-picker.js')),
);
registerHalogenComponent(
    'LocationColumn',
    lazy(() => location().then((module) => ({ default: module.LocationColumn }))),
);
registerHalogenComponent(
    'LocationEntry',
    lazy(() => location().then((module) => ({ default: module.LocationEntry }))),
);
registerHalogenComponent(
    'NextMeetup',
    lazy(() => import('./halogen/next-meetup.js')),
);
registerHalogenPage('Calendar', () => import('./halogen/calendar.js'));
