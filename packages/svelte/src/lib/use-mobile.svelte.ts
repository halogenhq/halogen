import { MediaQuery } from 'svelte/reactivity';

// The sidebar primitive's own switch, at its `md`.
export function useIsMobile(): { readonly current: boolean } {
    return new MediaQuery('max-width: 767px');
}
