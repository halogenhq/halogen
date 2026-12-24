// What `svelte-check` proves of the page map: it has a loader for each `PageComponent`, and a map that lacks one fails.
import type { PageMap, pages } from './pages';

type IsPageMap<T extends PageMap> = T;

export type Complete = IsPageMap<typeof pages>;

// @ts-expect-error A map without one of the server's pages, here the error page, isn't a page map.
export type WithoutErrorPage = IsPageMap<Omit<typeof pages, 'Halogen/Error'>>;
