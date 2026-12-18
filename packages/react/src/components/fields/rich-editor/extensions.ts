import type { TextColor } from '@halogenhq/core';
import { Extension, Mark, Node, mergeAttributes, type Editor } from '@tiptap/core';
import Image, { type ImageOptions } from '@tiptap/extension-image';
import type { Node as ProseMirrorNode } from '@tiptap/pm/model';
import { Plugin, type EditorState } from '@tiptap/pm/state';
import type { EditorView } from '@tiptap/pm/view';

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

// As the server's sanitizer keeps them.
const MAX_GRID_COLUMNS = 12;

// `data-id` holds a stored file's path, or until the save stores it, an upload's token, and `source` gives its URL. A
// private file's image has no `src` in the stored content, so the editor shows it from its signed URL, which a shared
// document never holds, as it would outlive it.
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

// Opens an article: blocks in a `<div class="lead">`, as Filament writes it.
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

// `data-color` holds the color's key, which the server checks against the field's colors, and the style its light and
// dark CSS colors through `light-dark()`.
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

function ancestor(state: EditorState, name: string): { node: ProseMirrorNode; pos: number } | undefined {
    const { $from } = state.selection;
    for (let depth = $from.depth; depth > 0; depth--) {
        const node = $from.node(depth);
        if (node.type.name === name) return { node, pos: $from.before(depth) };
    }
    return undefined;
}

export const GridColumn = Node.create({
    name: 'gridColumn',
    content: 'block+',
    isolating: true,
    parseHTML: () => [{ tag: 'div[data-type="gridColumn"]' }],
    renderHTML: ({ HTMLAttributes }) => ['div', mergeAttributes(HTMLAttributes, { 'data-type': 'gridColumn' }), 0],
});

// The columns sit side by side from `sm` up: a `<div data-type="grid" data-cols="2">` of `<div
// data-type="gridColumn">`s, as the server's sanitizer keeps them.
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

// A floating toolbar shows for the node.
export function isIn(editor: Editor, name: string): boolean {
    return ancestor(editor.state, name) !== undefined;
}

type Margin = { top: number; bottom: number; left: number; right: number };

// ProseMirror keeps 5 px around the caret, and scrolls only once it leaves the viewport, whatever covers the page.
// Before each of its scrolls, the plugin sets both to the document's scroll padding, which holds the top bar and the
// action bar, with the editor's sticky toolbar under the first, so that typing never leaves the line under a bar. It
// writes its own props, which ProseMirror's `Plugin` copied from these and reads right after. An editor with a height
// of its own scrolls inside itself, and keeps ProseMirror's margin.
export const StickyBarsMargin = Extension.create({
    name: 'stickyBarsMargin',
    addProseMirrorPlugins() {
        return [
            new Plugin({
                props: {
                    handleScrollToSelection(view) {
                        const clear = clearOfBars(view);
                        this.props.scrollMargin = clear;
                        this.props.scrollThreshold = clear;
                        return false;
                    },
                },
            }),
        ];
    },
});

function clearOfBars(view: EditorView): Margin {
    if (getComputedStyle(view.dom).overflowY !== 'visible') return { top: 5, bottom: 5, left: 5, right: 5 };
    const root = getComputedStyle(document.documentElement);
    const toolbar = view.dom.parentElement?.previousElementSibling;
    const stuck = toolbar?.getAttribute('role') === 'toolbar' && getComputedStyle(toolbar).position === 'sticky';
    const top = (parseFloat(root.scrollPaddingTop) || 0) + (stuck ? toolbar.getBoundingClientRect().height : 0);
    const bottom = parseFloat(root.scrollPaddingBottom) || 0;
    return { top: Math.max(top, 5), bottom: Math.max(bottom, 5), left: 5, right: 5 };
}
