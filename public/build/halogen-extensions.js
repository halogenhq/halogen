// The demo's asset module (`Panel::asset_module`), which registers its components, pages and icons with the panel.
// It is written by hand as a plain ES module, so that the demo runs without Node; a host with a build writes it in
// TypeScript, typed by the `.gen.ts` files that `cargo test` exports to `resources/js/halogen`, and builds it with the
// panel's modules left external. The page's import map resolves `@halogenhq/core/registry` to the panel's own registry.
// Its registrations import nothing of a framework: each component and page goes by its loader, which the panel's
// renderer loads the first time a page shows it, and each icon by its lucide icon node. The utilities of its components
// are in the demo's theme, `public/build/halogen/theme.css`, which `npm run build:theme` compiles from
// `resources/css/halogen/theme.css`.
import { registerHalogenComponent, registerHalogenIcon, registerHalogenPage } from '@halogenhq/core/registry';

const location = () => import('./halogen/location.js');

registerHalogenComponent('MapPicker', () => import('./halogen/map-picker.js'));
registerHalogenComponent('LocationColumn', () => location().then((module) => ({ default: module.LocationColumn })));
registerHalogenComponent('LocationEntry', () => location().then((module) => ({ default: module.LocationEntry })));
registerHalogenComponent('NextMeetup', () => import('./halogen/next-meetup.js'));
registerHalogenPage('Calendar', () => import('./halogen/calendar.js'));

// The anvil of the magazine's logo, which `Panel::icons` puts on the dashboard's navigation item, on lucide's 24 by 24
// grid. It is filled rather than stroked, in the color of the text around it, as the panel's own icons are.
registerHalogenIcon('forge-anvil', [
    ['path', { d: 'M4.5 7.5h15v3H15V21H9V10.5H4.5z', fill: 'currentColor', stroke: 'none' }],
    ['path', { d: 'M6 3h12l1.5 3h-15z', fill: 'currentColor', stroke: 'none', opacity: 0.55 }],
]);
