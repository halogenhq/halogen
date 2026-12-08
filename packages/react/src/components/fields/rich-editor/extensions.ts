import type { TextColor } from '@halogenhq/core';
import { Mark, Node, mergeAttributes, type Editor } from '@tiptap/core';
import Image, { type ImageOptions } from '@tiptap/extension-image';
import type { Node as ProseMirrorNode } from '@tiptap/pm/model';
import type { EditorState } from '@tiptap/pm/state';

declare module '@tiptap/core' {
    interface Commands<ReturnType> {
        lead: { toggleLead: () => ReturnType };
        small: { toggleSmall: () => ReturnType };
        textColor: { setTextColor: (name: string) => ReturnType; unsetTextColor: () => ReturnType };
        grid: {
            insertGrid: () => ReturnType;
            addGridColumnBefore: () => ReturnType;
            addGridColumnAfter: () => ReturnType;
            deleteGridColumn: () => ReturnType;
            deleteGrid: () => ReturnType;
        };
    }
}

/** The most columns a grid takes, as the server's sanitizer keeps them. */
const MAX_GRID_COLUMNS = 12;

/**
 * An image that holds the file it shows in `data-id`: a stored file's path, or until the save stores it, an upload's
 * token. It shows from the URL that `source` gives its `data-id`, the record's URL of a stored file or this page's
 * preview of an upload, or else from its `src`. A private file's image has no `src` in the stored content, so the editor
 * shows it from its signed URL, which a shared document never holds, as it would outlive it.
 */
export const AttachedImage = Image.extend<ImageOptions & { source?: (id: string) => string | undefined }>({
    addOptions() {
        return { ...this.parent!(), source: undefined };
    },
    addAttributes() {
        return {
            ...this.parent?.(),
            src: {
                default: null,
                renderHTML: (attributes) => {
                    const src =
                        (typeof attributes.id === 'string' && this.options.source?.(attributes.id)) || attributes.src;
                    return src ? { src } : {};
                },
            },
            id: {
                default: null,
                parseHTML: (element) => element.getAttribute('data-id'),
                renderHTML: (attributes) => (attributes.id ? { 'data-id': attributes.id } : {}),
            },
        };
    },
    parseHTML() {
        return [{ tag: 'img[src]:not([src^="data:"])' }, { tag: 'img[data-id]' }];
    },
});

/** A lead paragraph, which opens an article: blocks in a `<div class="lead">`, as Filament writes it. */
export const Lead = Node.create({
    name: 'lead',
    group: 'block',
    content: 'block+',
    defining: true,
    parseHTML: () => [{ tag: 'div.lead' }],
    renderHTML: ({ HTMLAttributes }) => ['div', mergeAttributes(HTMLAttributes, { class: 'lead' }), 0],
    addCommands() {
        return {
            toggleLead:
                () =>
                ({ commands }) =>
                    commands.toggleWrap(this.name),
        };
    },
});

/** Small print, in a `<small>`. */
export const Small = Mark.create({
    name: 'small',
    parseHTML: () => [{ tag: 'small' }],
    renderHTML: ({ HTMLAttributes }) => ['small', HTMLAttributes, 0],
    addCommands() {
        return {
            toggleSmall:
                () =>
                ({ commands }) =>
                    commands.toggleMark(this.name),
        };
    },
});

/**
 * Text in one of the editor's colors: a `<span>` whose `data-color` holds the color's key, which the server checks
 * against the field's colors, and whose style holds its light and dark CSS colors through `light-dark()`.
 */
export const TextColorMark = Mark.create<{ colors: TextColor[] }>({
    name: 'textColor',
    addOptions: () => ({ colors: [] }),
    addAttributes() {
        return {
            'data-color': {
                default: null,
                parseHTML: (element) => element.getAttribute('data-color'),
                renderHTML: (attributes) => {
                    const name = attributes['data-color'];
                    const color = this.options.colors.find((color) => color.name === name);
                    if (!color) return {};
                    return { 'data-color': name, style: `color: light-dark(${color.color}, ${color.darkColor})` };
                },
            },
        };
    },
    parseHTML: () => [{ tag: 'span[data-color]' }],
    renderHTML: ({ HTMLAttributes }) => ['span', HTMLAttributes, 0],
    addCommands() {
        return {
            setTextColor:
                (name) =>
                ({ commands }) =>
                    commands.setMark(this.name, { 'data-color': name }),
            unsetTextColor:
                () =>
                ({ commands }) =>
                    commands.unsetMark(this.name),
        };
    },
});

/** The innermost node named `name` around the selection, with where it starts. */
export function ancestor(state: EditorState, name: string): { node: ProseMirrorNode; pos: number } | undefined {
    const { $from } = state.selection;
    for (let depth = $from.depth; depth > 0; depth--) {
        const node = $from.node(depth);
        if (node.type.name === name) return { node, pos: $from.before(depth) };
    }
    return undefined;
}

/** A column of a grid. */
export const GridColumn = Node.create({
    name: 'gridColumn',
    content: 'block+',
    isolating: true,
    parseHTML: () => [{ tag: 'div[data-type="gridColumn"]' }],
    renderHTML: ({ HTMLAttributes }) => ['div', mergeAttributes(HTMLAttributes, { 'data-type': 'gridColumn' }), 0],
});

/**
 * A grid of columns, which sit side by side from `sm` up: a `<div data-type="grid" data-cols="2">` of
 * `<div data-type="gridColumn">`s, as the server's sanitizer keeps them.
 */
export const Grid = Node.create({
    name: 'grid',
    group: 'block',
    content: 'gridColumn+',
    defining: true,
    addAttributes: () => ({
        cols: {
            default: 2,
            parseHTML: (element) => Number(element.getAttribute('data-cols')) || 2,
            renderHTML: (attributes) => ({ 'data-cols': attributes.cols }),
        },
    }),
    parseHTML: () => [{ tag: 'div[data-type="grid"]' }],
    renderHTML: ({ HTMLAttributes }) => ['div', mergeAttributes(HTMLAttributes, { 'data-type': 'grid' }), 0],
    addCommands() {
        const addColumn =
            (after: boolean) =>
            () =>
            ({ state, tr, dispatch }: { state: EditorState; tr: EditorState['tr']; dispatch?: unknown }) => {
                const grid = ancestor(state, 'grid');
                const column = ancestor(state, 'gridColumn');
                const type = state.schema.nodes.gridColumn;
                if (!grid || !column || grid.node.childCount >= MAX_GRID_COLUMNS) return false;
                const filled = type.createAndFill();
                if (!filled) return false;
                if (dispatch) {
                    tr.insert(after ? column.pos + column.node.nodeSize : column.pos, filled);
                    tr.setNodeMarkup(grid.pos, undefined, { ...grid.node.attrs, cols: grid.node.childCount + 1 });
                }
                return true;
            };
        return {
            insertGrid:
                () =>
                ({ commands }) =>
                    commands.insertContent({
                        type: this.name,
                        attrs: { cols: 2 },
                        content: [1, 2].map(() => ({ type: 'gridColumn', content: [{ type: 'paragraph' }] })),
                    }),
            addGridColumnBefore: addColumn(false),
            addGridColumnAfter: addColumn(true),
            deleteGridColumn:
                () =>
                ({ state, tr, dispatch, commands }) => {
                    const grid = ancestor(state, 'grid');
                    const column = ancestor(state, 'gridColumn');
                    if (!grid || !column) return false;
                    if (grid.node.childCount <= 1) return commands.deleteGrid();
                    if (dispatch) {
                        tr.delete(column.pos, column.pos + column.node.nodeSize);
                        tr.setNodeMarkup(grid.pos, undefined, { ...grid.node.attrs, cols: grid.node.childCount - 1 });
                    }
                    return true;
                },
            deleteGrid:
                () =>
                ({ state, tr, dispatch }) => {
                    const grid = ancestor(state, 'grid');
                    if (!grid) return false;
                    if (dispatch) {
                        const blocks: ProseMirrorNode[] = [];
                        grid.node.forEach((column) => column.forEach((block) => blocks.push(block)));
                        tr.replaceWith(grid.pos, grid.pos + grid.node.nodeSize, blocks);
                    }
                    return true;
                },
        };
    },
});

/** Whether the cursor is in a node named `name`, as a floating toolbar shows for it. */
export function isIn(editor: Editor, name: string): boolean {
    return ancestor(editor.state, name) !== undefined;
}
