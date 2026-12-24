// The asset module of The Forge that Svelte draws, as `resources/js/halogen-extensions.ts` is React's: it registers the
// same components, whose props the same `.schema.d.ts` files describe.
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('MapPicker', () => import('./components/map-picker.svelte'));
registerHalogenComponent('LocationColumn', () => import('./components/location-column.svelte'));
registerHalogenComponent('LocationEntry', () => import('./components/location-entry.svelte'));
registerHalogenComponent('NextMeetup', () => import('./components/next-meetup.svelte'));
