// The asset module of The Forge that Svelte draws, as `react/halogen-extensions.ts` is React's: it registers the same
// components, whose props the same `.schema.d.ts` files describe.
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('NextMeetup', () => import('./components/next-meetup.svelte'));
