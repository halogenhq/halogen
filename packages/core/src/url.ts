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

// The path and the query of `url`, without the origin that the application's own URL builds.
export function pathOf(url: string): string {
    const target = resolveUrl(url);
    return target.pathname + target.search;
}
