import { HttpResponseError } from '@inertiajs/core';
import { http } from '@inertiajs/react';

type Upload = {
    /** The panel's path, whose `uploads` route takes the file. */
    panelPath: string;
    /** The slug of the resource whose form holds the field. */
    resource?: string;
    /** The route key of the record that the edit page edits, whose update the upload is for. */
    record?: string;
    /** The name of the field that uploads the file: a file upload, or a rich editor that attaches it. */
    field: string;
    file: File;
    signal?: AbortSignal;
    /** Called with the percentage of the file that has uploaded. */
    onProgress?: (progress: number) => void;
};

/**
 * Uploads a file for a field to `{panel}/uploads`, which validates it with the field's rules, and returns the token
 * that the form submits in the file's place.
 */
export async function uploadFile({
    panelPath,
    resource,
    record,
    field,
    file,
    signal,
    onProgress,
}: Upload): Promise<string> {
    const data = new FormData();
    data.append('resource', resource ?? '');
    if (record !== undefined) data.append('record', record);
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
