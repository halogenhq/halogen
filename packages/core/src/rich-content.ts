// `@halogenhq/core/rich-content`: what a rich editor asks the server for, its mentions and its custom blocks, and how
// a Markdown editor holds its attached images. Only the editors import it, so it is an entry of its own, which the
// panel's shell leaves out.
import { http, HttpResponseError } from '@inertiajs/core';
import type { RichEditorBlockForm, RichEditorBlockPreview, SelectOption } from './contract.gen';
import { afterWrites } from './writes';

/** The URL of an editor's own routes: `{resource}/fields/{name}`, under the URL of the resource whose form holds it. */
export function editorUrl(resourceUrl: string, name: string): string {
    return `${resourceUrl}/fields/${encodeURIComponent(name)}`;
}

async function request<T>(config: {
    method: 'get' | 'post';
    url: string;
    params?: Record<string, string>;
    data?: unknown;
    signal?: AbortSignal;
}): Promise<T> {
    // A background request, which waits for a save in flight rather than race it for the session.
    await afterWrites();
    config.signal?.throwIfAborted();
    // Inertia's client, which sends the XSRF token and runs the app's request handlers.
    const response = await http.getClient().request({
        method: config.method,
        url: config.url,
        params: config.params,
        data: config.data === undefined ? undefined : JSON.stringify(config.data),
        headers: {
            Accept: 'application/json',
            ...(config.data === undefined ? {} : { 'content-type': 'application/json' }),
        },
        signal: config.signal,
    });
    return JSON.parse(response.data) as T;
}

/** The records that the editor at `url` offers to mention for what the user typed after `@`. */
export function searchMentions(url: string, search: string, signal?: AbortSignal): Promise<SelectOption[]> {
    return request({ method: 'get', url: `${url}/mentions`, params: search ? { search } : {}, signal });
}

/** The modal of the custom block `block` of the editor at `url`: its heading and its form. */
export function blockForm(url: string, block: string, signal?: AbortSignal): Promise<RichEditorBlockForm> {
    return request({ method: 'get', url: `${url}/blocks/${encodeURIComponent(block)}`, signal });
}

/** A custom block that the server refused: the errors of its form's fields, by field. */
export class BlockInvalid extends Error {
    constructor(readonly errors: Record<string, string>) {
        super(`invalid fields: ${Object.keys(errors).join(', ')}`);
    }
}

/**
 * The config and the preview of the custom block `block` that `values`, its form's, make, which the server validates
 * with the form's rules. Invalid values reject with `BlockInvalid`, any other failure as it failed.
 */
export async function previewBlock(
    url: string,
    block: string,
    values: Record<string, unknown>,
): Promise<RichEditorBlockPreview> {
    try {
        return await request({ method: 'post', url: `${url}/blocks/${encodeURIComponent(block)}`, data: values });
    } catch (failure) {
        if (failure instanceof HttpResponseError && failure.response.status === 422) {
            const body = JSON.parse(failure.response.data) as { errors?: Record<string, string[] | string> };
            const errors = Object.fromEntries(
                Object.entries(body.errors ?? {}).map(([field, messages]) => [
                    field,
                    Array.isArray(messages) ? (messages[0] ?? '') : messages,
                ]),
            );
            throw new BlockInvalid(errors);
        }
        throw failure;
    }
}

/** The previews of the blocks that the content holds, by editor, block and config, which every editor shares. */
const previews = new Map<string, Promise<string>>();

/**
 * The preview of a block that the content holds, with the config it stores: the server's, once for each editor, block
 * and config, so that the editor shows the block as the application renders it. The server doesn't check a stored
 * config against the block's form, so a card whose meetup has started since keeps its preview.
 */
export function storedBlockPreview(url: string, block: string, config: Record<string, unknown>): Promise<string> {
    const key = JSON.stringify([url, block, config]);
    let preview = previews.get(key);
    if (!preview) {
        preview = request<RichEditorBlockPreview>({
            method: 'post',
            url: `${url}/blocks/${encodeURIComponent(block)}/preview`,
            data: config,
        }).then((answer) => answer.preview);
        // A failed preview is asked for again the next time, rather than kept.
        preview.catch(() => previews.delete(key));
        previews.set(key, preview);
    }
    return preview;
}

/** Keeps the preview that the server answered for a block that the user inserted or edited, for the editor to show. */
export function rememberBlockPreview(
    url: string,
    block: string,
    config: Record<string, unknown>,
    preview: string,
): void {
    previews.set(JSON.stringify([url, block, config]), Promise.resolve(preview));
}

/**
 * The Markdown of an attached image, `![name](token)`, which the save turns into the image's URL. The name's brackets
 * and backslashes are escaped, so that it stays the image's text.
 */
export function markdownImage(name: string, token: string): string {
    return `![${name.replace(/[\\[\]]/g, (char) => `\\${char}`)}](${token})`;
}

/** `markdown` with each token of `sources` replaced by its source, such as a local preview of the upload. */
export function withImageSources(markdown: string, sources: ReadonlyMap<string, string>): string {
    let shown = markdown;
    for (const [token, source] of sources) {
        if (shown.includes(token)) shown = shown.split(token).join(source);
    }
    return shown;
}
