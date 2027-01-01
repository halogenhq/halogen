// `@halogenhq/core/upload`: what a file field, a rich editor's attachments and an action's modal upload, and how. Only
// a renderer's form controls and modals import it, so it is an entry of its own, which the panel's shell leaves out.
import type { UploadRequest, UploadTarget, UploadToken, FileUrls, FileDetailsByPath } from './contract.gen';
import type { FieldUpload } from './custom';
import { isObject } from './json';
import { endSession } from './session-ended';
import { errorMessage, fieldErrors, isUnauthenticated, requestJson } from './writes';

type Upload = {
    // The panel's path, whose `uploads` route takes the file.
    panelPath: string;
    target: UploadTarget;
    // The path of the field that uploads the file, a file upload or an editor that attaches it, in the form's schema:
    // its name, or in a list's items, the list's name and its own, as `speakers.headshot`, and for a builder's blocks,
    // the type of block between them, as `sections.sponsor.logo`, which every item shares.
    field: string;
    file: File;
    signal?: AbortSignal;
    // Called with the percentage of the file that has uploaded.
    onProgress?: (progress: number) => void;
};

// Uploads a file for a field to `{panel}/uploads`, which validates it with the field's rules, and returns the token
// that the form or the modal submits in the file's place. What the upload is for goes in the query string, which the
// server authorizes before it reads the file.
/** @internal */
export async function uploadFile({ panelPath, target, field, file, signal, onProgress }: Upload): Promise<string> {
    const request: UploadRequest = { ...target, field };
    const query = new URLSearchParams();
    for (const [key, value] of Object.entries(request)) {
        if (typeof value === 'string') query.append(key, value);
    }
    const data = new FormData();
    data.append('file', file);
    const { token } = await requestJson<UploadToken>({
        method: 'post',
        url: `${panelPath}/uploads?${query.toString()}`,
        data,
        signal,
        onUploadProgress: (event) => onProgress?.(event.total ? Math.round((event.loaded / event.total) * 100) : 0),
    }).catch((failure: unknown) => {
        if (isUnauthenticated(failure)) endSession(failure);
        throw failure;
    });
    return token;
}

// The `upload` of a host's field at `field` in the form, whose save is `target`. `track` counts each upload among those
// that the save waits for. A form that saves no record has no target, and its uploads reject.
/** @internal */
export function fieldUpload({
    panelPath,
    target,
    field,
    track,
}: {
    panelPath: string;
    target: UploadTarget | undefined;
    field: string;
    track?: () => () => void;
}): FieldUpload {
    return async (file, options) => {
        if (!target) throw new Error(`The form of ${field} saves no record, so it takes no upload.`);
        const end = track?.();
        try {
            return await uploadFile({ panelPath, target, field, file, ...options });
        } finally {
            end?.();
        }
    };
}

// The server's message for an upload that it rejected: the file's first error, such as a rule's, or else its message.
export function uploadError(failure: unknown): string | undefined {
    return fieldErrors(failure)?.file ?? errorMessage(failure);
}

// The name that a stored file at `path` had on the user's computer, from `names`, the value of the field that keeps
// them: an object of names by path for a list, or one file's name.
/** @internal */
export function storedFileName(names: unknown, path: string): string | undefined {
    if (typeof names === 'string') return names === '' ? undefined : names;
    if (!isObject(names)) return undefined;
    const name = names[path];
    return typeof name === 'string' ? name : undefined;
}

// Runs the tasks given to the returned function at most `limit` at a time, in the order given, as a field's
// `maxParallelUploads` uploads its files: each task starts once one before it ends.
/** @internal */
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

// Call it before a change to the files of the field whose browse button has `id`, and what it returns once the change is
// drawn: as the change takes the focused control away, the next file's Remove takes the focus, the one before it, or the
// browse button. The image editor's controls are in a dialog of their own, outside the field.
/** @internal */
export function holdFileFocus(id: string): () => void {
    const held = document.activeElement;
    const label = document.querySelector(`[data-field-control="${CSS.escape(id)}"]`);
    const field = (held?.closest('[role="dialog"]') ? label : held)?.closest('[data-slot="field"]');
    const removes = () => [...(field?.querySelectorAll<HTMLElement>('[data-file-remove]') ?? [])];
    const at = removes().findIndex((remove) => remove === held);
    return () => {
        if (!field || held?.isConnected || document.activeElement !== document.body) return;
        const left = removes();
        const next = at < 0 ? undefined : (left[at] ?? left[at - 1]);
        (next ?? document.getElementById(id) ?? left.at(-1))?.focus();
    };
}

// `target` is what the file fields upload for: a resource's form or a schema page's, or an action's modal. `urls` show
// the record's files, `downloadUrls` download them and `details` say what the viewer shows of them, by field path.
export type FormFiles = {
    target: UploadTarget;
    urls?: FileUrls;
    downloadUrls?: FileUrls;
    details?: FileDetailsByPath;
    // Whom the form is about, whose initials an empty avatar shows.
    person?: string;
};

// A file that uploads, or failed to.
export type PendingUpload = {
    key: number;
    name: string;
    progress: number;
    error?: string;
    controller: AbortController;
};

// Who owns the actions whose modals' file fields upload: a resource, by its slug, or a schema page, by its path.
/** @internal */
export type UploadOwner = { resource: string } | { page: string };

// What they upload for: the action of its owner, on the record that it runs on.
/** @internal */
export function uploadTarget(owner: UploadOwner, action: string, key: string | undefined): UploadTarget {
    if ('page' in owner) return { page: owner.page, action };
    return { resource: owner.resource, action, ...(key !== undefined && { record: key }) };
}

// A file input's `accept`. The types are MIME types, and extensions with or without their dot.
/** @internal */
export function acceptedTypes(types: string[], image: boolean): string | undefined {
    if (types.length === 0) return image ? 'image/*' : undefined;
    return types.map((type) => (type.includes('/') || type.startsWith('.') ? type : `.${type}`)).join(',');
}
