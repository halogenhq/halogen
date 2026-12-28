/** @module @internal */

// `@halogenhq/core/rich-content`: what a rich editor asks the server for, its mentions and its custom blocks, and how
// a Markdown editor holds its attached images. Only the editors import it, so it is an entry of its own, which the
// panel's shell leaves out.
import type { RichEditorBlockForm, RichEditorBlockPreview, SelectOption } from './contract.gen';
import { fieldQuery } from './field-url';
import { fieldErrors, requestJson } from './writes';

// `resourceUrl` is the URL of the resource whose form holds the editor, and `record` the route key of the record that the
// form edits.
export function editorUrl(resourceUrl: string, name: string, record?: string): string {
    return `${resourceUrl}/fields/${encodeURIComponent(name)}${fieldQuery({ record })}`;
}

function under(url: string, path: string): string {
    const [editor, query] = url.split('?');
    return `${editor}/${path}${query === undefined ? '' : `?${query}`}`;
}

// `search` is what the user typed after `@`.
export function searchMentions(url: string, search: string, signal?: AbortSignal): Promise<SelectOption[]> {
    return requestJson({ method: 'get', url: under(url, 'mentions'), params: search ? { search } : {}, signal });
}

export function blockForm(url: string, block: string, signal?: AbortSignal): Promise<RichEditorBlockForm> {
    return requestJson({ method: 'get', url: under(url, `blocks/${encodeURIComponent(block)}`), signal });
}

// The errors of a refused block's form, by field.
export class BlockInvalid extends Error {
    constructor(readonly errors: Record<string, string>) {
        super(`invalid fields: ${Object.keys(errors).join(', ')}`);
    }
}

// The server validates `values` with the form's rules: invalid ones reject with `BlockInvalid`.
export async function previewBlock(
    url: string,
    block: string,
    values: Record<string, unknown>,
): Promise<RichEditorBlockPreview> {
    try {
        return await requestJson({
            method: 'post',
            url: under(url, `blocks/${encodeURIComponent(block)}`),
            data: values,
        });
    } catch (failure) {
        const errors = fieldErrors(failure);
        throw errors ? new BlockInvalid(errors) : failure;
    }
}

// By editor, block and config, which every editor shares.
const previews = new Map<string, Promise<string>>();

// Asks the server once for each editor, block and config, so that the editor shows the block as the application renders
// it. The server doesn't check a stored config against the block's form, so a card whose meetup has started since keeps
// its preview.
export function storedBlockPreview(url: string, block: string, config: Record<string, unknown>): Promise<string> {
    const key = JSON.stringify([url, block, config]);
    let preview = previews.get(key);
    if (!preview) {
        preview = requestJson<RichEditorBlockPreview>({
            method: 'post',
            url: under(url, `blocks/${encodeURIComponent(block)}/preview`),
            data: config,
        }).then((answer) => answer.preview);
        // A failed preview is asked for again the next time, rather than kept.
        preview.catch(() => previews.delete(key));
        previews.set(key, preview);
    }
    return preview;
}

// `html`, rich text that the server and `renderMarkdown` sanitized, with each custom block as the server previews it. A
// block without a preview shows `failed`.
export async function withStoredBlocks(url: string, html: string, failed: string): Promise<string> {
    const { body } = new DOMParser().parseFromString(html, 'text/html');
    await Promise.all(
        Array.from(body.querySelectorAll<HTMLElement>('div[data-type="customBlock"]'), async (block) => {
            const { id = '', config = '{}' } = block.dataset;
            try {
                block.innerHTML = await storedBlockPreview(url, id, JSON.parse(config) as Record<string, unknown>);
            } catch {
                block.textContent = failed;
            }
        }),
    );
    return body.innerHTML;
}

// For a block that the user inserted or edited, whose preview the server answered already.
export function rememberBlockPreview(
    url: string,
    block: string,
    config: Record<string, unknown>,
    preview: string,
): void {
    previews.set(JSON.stringify([url, block, config]), Promise.resolve(preview));
}

// The save turns the token into the image's URL. The name's brackets and backslashes are escaped, so that it stays the
// image's text.
export function markdownImage(name: string, token: string): string {
    return `![${name.replace(/[\\[\]]/g, (char) => `\\${char}`)}](${token})`;
}

// A source is such as a local preview of the upload.
export function withImageSources(markdown: string, sources: ReadonlyMap<string, string>): string {
    let shown = markdown;
    for (const [token, source] of sources) {
        if (shown.includes(token)) shown = shown.split(token).join(source);
    }
    return shown;
}
