// `@halogenhq/core/upload`: what a file field, a rich editor's attachments and an action's modal upload, and how. Only
// a renderer's form controls and modals import it, so it is an entry of its own, which the panel's shell leaves out.
import { http, HttpResponseError } from '@inertiajs/core';
import { afterWrites } from './writes';

/**
 * What an upload is for, which its token binds to: a resource's form, on the edit page of the record `record`, or
 * the modal of one of its actions, on the record `record` for an action that runs on one; or a schema page's form, or
 * the modal of one of its header actions.
 */
export type UploadTarget = { resource: string; record?: string; action?: string } | { page: string; action?: string };

/**
 * What the file fields of an action's modal upload for, from the endpoint `url` that runs the action under `baseUrl`,
 * the URL of the resource `slug` or of the schema page `slug`, as `owner` says: a resource's action on a record,
 * `{base}/{record}/actions/{name}`, or on none, `{base}/actions/{name}`, and a page's header action. A footer action's
 * endpoint, `…/actions/publish.schedule-post`, names it after the action that it opens from. Any other endpoint, such as
 * a relation manager's, takes no upload.
 */
export function actionUploadTarget(
    owner: 'resource' | 'page',
    slug: string,
    baseUrl: string,
    url: string,
): UploadTarget | undefined {
    const [path] = url.split(/[?#]/);
    if (!path.startsWith(`${baseUrl}/`)) return undefined;
    const match = /^(?:([^/]+)\/)?actions\/([^/]+)$/.exec(path.slice(baseUrl.length + 1));
    if (!match) return undefined;
    const [, record, action] = match;
    if (owner === 'page') return record === undefined ? { page: slug, action: decodeURIComponent(action) } : undefined;
    return {
        resource: slug,
        action: decodeURIComponent(action),
        ...(record !== undefined && { record: decodeURIComponent(record) }),
    };
}

type Upload = {
    /** The panel's path, whose `uploads` route takes the file. */
    panelPath: string;
    target: UploadTarget;
    /**
     * The path of the field that uploads the file, a file upload or a rich editor that attaches it: its name, or in a
     * repeater's items, the repeater's name and its own, as `speakers.photo` (see `uploadFieldPath`).
     */
    field: string;
    file: File;
    signal?: AbortSignal;
    /** Called with the percentage of the file that has uploaded. */
    onProgress?: (progress: number) => void;
};

/**
 * Uploads a file for a field to `{panel}/uploads`, which validates it with the field's rules, and returns the token
 * that the form or the modal submits in the file's place. The upload is a background request, so it starts once no
 * save is in flight, which it would race for the session.
 */
export async function uploadFile({ panelPath, target, field, file, signal, onProgress }: Upload): Promise<string> {
    await afterWrites();
    signal?.throwIfAborted();
    const data = new FormData();
    for (const [key, value] of Object.entries(target)) {
        if (typeof value === 'string') data.append(key, value);
    }
    data.append('field', field);
    data.append('file', file);
    // Inertia's client, which sends the XSRF token and runs the app's request handlers.
    const response = await http.getClient().request({
        method: 'post',
        url: `${panelPath}/uploads`,
        data,
        headers: { Accept: 'application/json' },
        signal,
        onUploadProgress: (event) => onProgress?.(event.total ? Math.round((event.loaded / event.total) * 100) : 0),
    });
    return (JSON.parse(response.data) as { token: string }).token;
}

/** The server's message for an upload that it rejected, such as one that its rules don't take. */
export function uploadError(failure: unknown): string | undefined {
    if (!(failure instanceof HttpResponseError)) return undefined;
    try {
        const body = JSON.parse(failure.response.data) as { message?: string; errors?: Record<string, string[]> };
        return body.errors?.file?.[0] ?? body.message;
    } catch {
        return undefined;
    }
}

/**
 * The path that an upload names its field by: the field's `name`, or in a repeater's items, whose controls' ids start
 * with `idPrefix`, such as `speakers.0.`, the repeater's name and the field's, as `speakers.photo`, which every item
 * shares.
 */
export function uploadFieldPath(idPrefix: string | undefined, name: string): string {
    const segments = (idPrefix ?? '').split('.').filter((segment) => segment !== '' && !/^\d+$/.test(segment));
    return [...segments, name].join('.');
}

/**
 * The name that a stored file at `path` had on the user's computer, from `names`, the value of the field that keeps
 * them: an object of names by path for a list, or one file's name.
 */
export function storedFileName(names: unknown, path: string): string | undefined {
    if (typeof names === 'string') return names === '' ? undefined : names;
    if (names === null || typeof names !== 'object' || Array.isArray(names)) return undefined;
    const name = (names as Record<string, unknown>)[path];
    return typeof name === 'string' ? name : undefined;
}

/**
 * Runs the tasks given to the returned function at most `limit` at a time, in the order given, as a field's
 * `maxParallelUploads` uploads its files: each task starts once one before it ends.
 */
export function createUploadQueue(limit: number = Infinity): <T>(task: () => Promise<T>) => Promise<T> {
    let running = 0;
    const waiting: (() => void)[] = [];
    const acquire = () => {
        if (running < limit) {
            running += 1;
            return Promise.resolve();
        }
        return new Promise<void>((resolve) => waiting.push(resolve));
    };
    // An ending task hands its place to the next one, which keeps the count where it was.
    const release = () => {
        const next = waiting.shift();
        if (next) next();
        else running -= 1;
    };
    return async (task) => {
        await acquire();
        try {
            return await task();
        } finally {
            release();
        }
    };
}
