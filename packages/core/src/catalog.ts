import type { Catalog } from './contract.gen';

// Each locale's messages, by the URL of their module, which names their hash.
const catalogs = new Map<string, Catalog>();
const loads = new Map<string, Promise<void>>();
const none: Catalog = {};

// Loads the module at a page's `panel.catalogUrl` once. A renderer waits for it before it renders the page, whose first
// render then has its words. One that fails to load is asked for again by the next page.
/** @internal */
export function loadCatalog(url: string): Promise<void> {
    if (catalogs.has(url)) return Promise.resolve();
    let load = loads.get(url);
    if (!load) {
        // Against the page, since another origin may serve the bundle that this runs in.
        load = import(/* @vite-ignore */ new URL(url, document.baseURI).href)
            .then((module: { default: Catalog }) => registerCatalog(url, module.default))
            .finally(() => loads.delete(url));
        loads.set(url, load);
    }
    return load;
}

// Gives the messages at `url` without a server, as a test or a preview does.
/** @internal */
export function registerCatalog(url: string, messages: Catalog): void {
    catalogs.set(url, messages);
}

export function catalogAt(url: string | undefined): Catalog {
    return (url && catalogs.get(url)) || none;
}
