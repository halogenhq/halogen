/**
 * The schemes that the panel links to, as `crates/halogen/src/url.rs` allows them for URL actions, record URLs, entries
 * and notifications' actions: any other, such as `javascript:`, could run script in the panel.
 */
const SCHEMES = ['http:', 'https:', 'mailto:', 'tel:'];

/** Whether `url`, relative or absolute, opens with one of the allowed schemes, as the browser parses it. */
export function isSafeUrl(url: string) {
    try {
        return SCHEMES.includes(new URL(url, window.location.href).protocol);
    } catch {
        return false;
    }
}
