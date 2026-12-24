// The asset module of The Forge that React draws (`Panel::asset_module`), which registers its components with the
// panel. Its build (`vite.config.ts`) leaves the panel's modules external, and the page's import map resolves
// `@halogenhq/core/registry` to the panel's own registry.
// Its registrations import nothing of a framework: each component goes by its loader, which the panel's
// renderer loads the first time a page shows it. The components are typed by the `.schema.d.ts` files that
// `npm run props:types` generates from `examples/forge/schemas`, and their utilities are in `theme.css`.
import { registerHalogenComponent } from '@halogenhq/core/registry';

const location = () => import('./components/location');

registerHalogenComponent('MapPicker', () => import('./components/map-picker'));
registerHalogenComponent('LocationColumn', () => location().then((module) => ({ default: module.LocationColumn })));
registerHalogenComponent('LocationEntry', () => location().then((module) => ({ default: module.LocationEntry })));
registerHalogenComponent('NextMeetup', () => import('./components/next-meetup'));

