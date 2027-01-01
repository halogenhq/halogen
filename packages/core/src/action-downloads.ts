import { router } from '@inertiajs/core';
import type { Flash } from './contract.gen';
import type { ShownFile } from './files';
import { isSafeUrl } from './url';
import { afterVisits } from './writes';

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

// A run that kept its file answers with its details. The browser shows one that it can through `open`, over the page
// that the run comes back to, once the run's modal has given the focus back, and downloads any other.
/** @internal */
export function followFiles(open: (file: ShownFile) => void): () => void {
    return router.on('flash', ({ detail }) => {
        const { file } = detail.flash as Flash;
        if (!file) return;
        const { viewer, url, downloadUrl } = file;
        if (viewer && url && isSafeUrl(url)) void afterVisits().then(() => open({ ...file, viewer, url }));
        else if (downloadUrl && isSafeUrl(downloadUrl)) window.location.assign(downloadUrl);
    });
}
