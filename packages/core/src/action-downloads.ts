import { router } from '@inertiajs/core';

// Inertia answers a run that downloads with the file's address, which carries no toast. A bulk run may have left records
// out, whose toast waits for the user's next request: the page asks for it, and the browser fetches the file after.
/** @internal */
export function followDownloads(): () => void {
    return router.on('location', ({ detail: { url, versionChange } }) => {
        if (versionChange || !/\/bulk-actions\/downloads\/[^/]+$/.test(url.pathname)) return;
        router.reload({
            only: ['errors'],
            // The server keeps a toast from a reload that doesn't save the session (`visitOptions`).
            headers: { 'X-Halogen-Save-Session': 'true' },
            preserveErrors: true,
            onFinish: () => window.location.assign(url),
        });
        return false;
    });
}
