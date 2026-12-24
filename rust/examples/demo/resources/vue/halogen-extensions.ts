// The asset module of The Forge that Vue draws, as `resources/js/halogen-extensions.ts` is React's: it registers the same
// components, whose props the same `.schema.d.ts` files describe.
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('MapPicker', () => import('./components/map-picker.vue'));
registerHalogenComponent('LocationColumn', () => import('./components/location-column.vue'));
registerHalogenComponent('LocationEntry', () => import('./components/location-entry.vue'));
registerHalogenComponent('NextMeetup', () => import('./components/next-meetup.vue'));
