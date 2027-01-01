// The schemes that the panel links to, as the server allows them: any other, such as `javascript:`, could run script in
// the panel.
const SCHEMES = ['http:', 'https:', 'mailto:', 'tel:'];

// The page's, or on the server that renders the page, which has none, an origin that stands for the panel's.
export function pageAddress(): string {
    return typeof window === 'undefined' ? 'http://localhost' : window.location.href;
}

// Against the page's address.
export function resolveUrl(url: string): URL {
    return new URL(url, pageAddress());
}

export function isSafeUrl(url: string): boolean {
    try {
        return SCHEMES.includes(resolveUrl(url).protocol);
    } catch {
        return false;
    }
}

// Whether an Inertia visit can follow `url`, as it can't leave the panel at `panelPath`. An address that doesn't parse,
// which a model may copy from a record, leads nowhere in the panel.
export function isPanelUrl(url: string, panelPath: string): boolean {
    let target: URL;
    try {
        target = resolveUrl(url);
    } catch {
        return false;
    }
    return (
        target.origin === new URL(pageAddress()).origin &&
        (target.pathname === panelPath || target.pathname.startsWith(`${panelPath}/`))
    );
}

// Whether a click on a link asks the browser for a tab, a window or a download, which a visit would take from it.
export function isBrowserClick(event: Event): boolean {
    return event instanceof MouseEvent && (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey);
}

// The path and the query of `url`, without the origin that the application's own URL builds.
export function pathOf(url: string): string {
    const target = resolveUrl(url);
    return target.pathname + target.search;
}

let isBooted = false;

// The document's own address, before the first page renders. In WebKit, a page that the browser leaves while its history
// still saves can put its address on the next document. Inertia reloads whatever the address says, so the first request
// that the page sends by itself would bring the page before back.
/** @internal */
export function restoreAddress(url: string): void {
    if (isBooted) return;
    isBooted = true;
    const { href, hash } = window.location;
    if (pathOf(url) !== pathOf(href)) window.history.replaceState(window.history.state, '', pathOf(url) + hash);
}

// As a visit's request names it, without the hash.
/** @internal */
export function requestUrl(url: URL | string): string {
    const parsed = new URL(url, window.location.href);
    parsed.hash = '';
    return parsed.href;
}
