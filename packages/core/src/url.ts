// The schemes that the panel links to, as the server allows them: any other, such as `javascript:`, could run script in
// the panel.
const SCHEMES = ['http:', 'https:', 'mailto:', 'tel:'];

export function isSafeUrl(url: string): boolean {
    try {
        return SCHEMES.includes(new URL(url, window.location.href).protocol);
    } catch {
        return false;
    }
}

// Whether an Inertia visit can follow `url`, as it can't leave the panel at `panelPath`.
export function isPanelUrl(url: string, panelPath: string): boolean {
    const target = new URL(url, window.location.href);
    return (
        target.origin === window.location.origin &&
        (target.pathname === panelPath || target.pathname.startsWith(`${panelPath}/`))
    );
}

// The path and the query of `url`, without the origin that the application's own URL builds.
export function pathOf(url: string): string {
    const target = new URL(url, window.location.href);
    return target.pathname + target.search;
}
