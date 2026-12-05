// The demo's asset module (`Panel::asset_module`), which registers its components, pages and icons with the panel.
// It is written by hand as a plain ES module, so that the demo runs without Node; a host with a build writes it in
// TypeScript, typed by the `.gen.ts` files that `cargo test` exports to `resources/js/halogen`, and builds it with the
// panel's modules left external. The page's import map resolves `react` and `@halogenhq/react/registry` to the
// panel's own copies. The utilities of its components are in the demo's theme, `public/build/halogen/theme.css`,
// which `npm run build:theme` compiles from `resources/css/halogen/theme.css`.
import { createElement as h, lazy } from 'react';
import { registerHalogenComponent, registerHalogenIcon, registerHalogenPage } from '@halogenhq/react/registry';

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

// The anvil of the magazine's logo, which `Panel::icons` puts on the dashboard's navigation item. It takes the color
// of the text around it, as the panel's own icons do.
registerHalogenIcon('forge-anvil', (props) =>
    h(
        'svg',
        { xmlns: 'http://www.w3.org/2000/svg', viewBox: '0 0 28 32', fill: 'currentColor', ...props },
        h('path', { d: 'M4 10h20v4h-6v14h-8V14H4z' }),
        h('path', { d: 'M6 4h16l2 4H4z', opacity: 0.55 }),
    ),
);
