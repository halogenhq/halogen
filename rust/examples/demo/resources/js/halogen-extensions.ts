// The demo's asset module (`Panel::asset_module`), which registers its components and its page with the panel.
// `npm run build:halogen` builds it into `public/build/halogen-extensions/extensions.js`, with its Vite manifest and the
// panel's modules left external (`vite.halogen.config.ts`), and the page's import map resolves
// `@halogenhq/core/registry` to the panel's own registry.
// Its registrations import nothing of a framework: each component and page goes by its loader, which the panel's
// renderer loads the first time a page shows it. The components are typed by the `.schema.d.ts` files that
// `npm run types:halogen` generates from the `.schema.json` beside them, and their utilities are in the demo's theme,
// `public/build/halogen/theme.css`, which `npm run build:theme` compiles from `resources/css/halogen/theme.css`.
import { registerHalogenComponent, registerHalogenPage } from '@halogenhq/core/registry';

const location = () => import('./halogen/components/location');

registerHalogenComponent('MapPicker', () => import('./halogen/components/map-picker'));
registerHalogenComponent('LocationColumn', () => location().then((module) => ({ default: module.LocationColumn })));
registerHalogenComponent('LocationEntry', () => location().then((module) => ({ default: module.LocationEntry })));
registerHalogenComponent('NextMeetup', () => import('./halogen/components/next-meetup'));
registerHalogenPage('Calendar', () => import('./halogen/pages/calendar'));

