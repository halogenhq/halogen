import type { FormDataConvertible } from '@inertiajs/core';
import { createDocument, type AnyExtension, type Editor, type JSONContent } from '@tiptap/core';
import type { Node as ProseMirrorNode } from '@tiptap/pm/model';
import { Selection } from '@tiptap/pm/state';
import type { Broadcasting } from './contract.gen';
import { isObject } from './json';

// By token. They outlive the editor, as a tab that hides it unmounts it.
const previews = new Map<string, string>();

// The URL that shows an attached image, by its path or token: the record's, or this page's preview of an upload.
export function imageSource(id: string, urls: Record<string, string> | undefined): string | undefined {
    return urls?.[id] ?? previews.get(id);
}

// An attached image shows from the URL that `urls` gives its path, or from this page's preview of an upload.
export function toContent(value: FormDataConvertible, urls?: Record<string, string>): string | JSONContent {
    const source = (id: string) => imageSource(id, urls);
    if (typeof value === 'string') {
        if (!value.includes('data-id')) return value;
        const document = new DOMParser().parseFromString(value, 'text/html');
        for (const image of document.querySelectorAll('img[data-id]')) {
            const src = source(image.getAttribute('data-id') ?? '');
            if (src) image.setAttribute('src', src);
        }
        return document.body.innerHTML;
    }
    if (isDocument(value)) return withSources(value, source);
    return '';
}

function withSources(node: JSONContent, source: (id: string) => string | undefined): JSONContent {
    const src = node.type === 'image' && typeof node.attrs?.id === 'string' ? source(node.attrs.id) : undefined;
    return {
        ...node,
        ...(src ? { attrs: { ...node.attrs, src } } : {}),
        ...(node.content ? { content: node.content.map((child) => withSources(child, source)) } : {}),
    };
}

// An editor is empty while it holds one empty paragraph or heading, and an empty table or section is content.
export function toValue(editor: Editor, json: boolean, nullable: boolean): FormDataConvertible {
    const { doc } = editor.state;
    if (editor.isEmpty && doc.childCount === 1 && doc.firstChild?.isTextblock) return json || nullable ? null : '';
    return json ? (editor.getJSON() as FormDataConvertible) : editor.getHTML();
}

// Compared as documents, since the editor writes a value's HTML its own way, such as a link's attributes in its order.
export function holds({ schema, state }: Editor, value: FormDataConvertible): boolean {
    return withoutLastLine(state.doc).eq(withoutLastLine(createDocument(toContent(value), schema)));
}

// TipTap ends a document whose last block is a list or an image with an empty paragraph.
function withoutLastLine(doc: ProseMirrorNode): ProseMirrorNode {
    const last = doc.lastChild;
    return last?.type.name === 'paragraph' && last.childCount === 0
        ? doc.cut(0, doc.content.size - last.nodeSize)
        : doc;
}

function isDocument(value: unknown): value is JSONContent {
    return isObject(value) && 'type' in value;
}

// The image of the upload `token`, which shows from this page's preview, which no other browser of a shared document
// could open. It is decorative until the user writes its alternative text: a file's name describes nothing.
export function insertUpload(editor: Editor, token: string, file: File): void {
    previews.set(token, URL.createObjectURL(file));
    const image = { type: 'image', attrs: { alt: '', id: token } };
    editor.chain().focus().insertContentAt(editor.state.selection.to, image).run();
    leaveImage(editor);
}

// An inserted image stays selected, and what the user types or inserts next would replace it.
function leaveImage(editor: Editor) {
    const { doc, selection } = editor.state;
    if (doc.resolve(selection.to).nodeAfter?.isTextblock) editor.commands.setTextSelection(selection.to + 1);
}

// Puts the cursor where `dropped` let its files go, as a browser does with text, for `insertUpload` to put them there.
export function placeCursor(editor: Editor, dropped: DragEvent): void {
    const { view } = editor;
    // The drop zone keeps the `drop` from the editor, whose line at the pointer would stay.
    view.dom.dispatchEvent(new Event('dragleave'));
    const place = view.posAtCoords({ left: dropped.clientX, top: dropped.clientY });
    // A file let go over the toolbar goes where the cursor is.
    if (place) view.dispatch(view.state.tr.setSelection(Selection.near(view.state.doc.resolve(place.pos))));
    view.focus();
}

// In place of the block at `pos`, or after the selection, so that a block that the user selected stays.
export function placeBlock(
    editor: Editor,
    attrs: { id: string; config: Record<string, unknown> },
    pos: number | undefined,
): void {
    const chain = editor.chain().focus();
    if (pos === undefined) {
        chain.insertContentAt(editor.state.selection.to, { type: 'customBlock', attrs }).run();
        return;
    }
    chain
        .command(({ tr }) => {
            tr.setNodeMarkup(pos, undefined, attrs);
            return true;
        })
        .run();
}

export type CollaborationTarget = {
    // The field's sync route and channel hang under the record's URL and presence channel.
    record: { url: string; presence: string };
    name: string;
    broadcasting: Broadcasting;
    // The document starts from the saved value without a draft.
    content: () => string | JSONContent;
};

// `seeded` says that the document started the draft from the saved value, and `refused` that the server didn't let the
// user join it, as when a condition disables the field on the record's saved values.
export type Collaborating = { extensions: AnyExtension[]; ready: boolean; seeded: boolean; refused: boolean };

export function documentKey(target: Pick<CollaborationTarget, 'record' | 'name'>): string {
    return `${target.record.url}\n${target.record.presence}\n${target.name}`;
}
