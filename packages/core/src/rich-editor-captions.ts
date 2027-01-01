import { Node, type Editor } from '@tiptap/core';
import { Fragment, type Node as ProseMirrorNode } from '@tiptap/pm/model';
import { NodeSelection, Plugin, TextSelection, type Selection, type Transaction } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import { isBlankText } from './whitespace';

// An image and its caption, which TipTap has no extension for. The user selects, moves and deletes the two as one, and
// an image without a caption stays the image alone.
export const Figure = Node.create({
    name: 'figure',
    group: 'block',
    content: 'image figcaption',
    isolating: true,
    allowGapCursor: false,
    parseHTML: () => [{ tag: 'figure', getAttrs: (element) => (isCaptionedImage(element) ? null : false) }],
    renderHTML: ({ HTMLAttributes }) => ['figure', HTMLAttributes, 0],
    addKeyboardShortcuts() {
        const enter = () =>
            this.editor.commands.command(({ tr, dispatch }) => {
                const { selection } = tr;
                if (!(selection instanceof NodeSelection) || selection.node.type !== this.type) return false;
                const start = selection.to - selection.node.lastChild!.nodeSize;
                if (dispatch) tr.setSelection(TextSelection.create(tr.doc, start)).scrollIntoView();
                return true;
            });
        return { ArrowDown: enter, ArrowRight: enter };
    },
    addProseMirrorPlugins() {
        const figure = this.type;
        return [
            new Plugin({
                props: {
                    handleDOMEvents: {
                        dragstart(view, { target }) {
                            if (!(target instanceof HTMLImageElement)) return false;
                            const { doc, tr } = view.state;
                            const $image = doc.resolve(view.posAtDOM(target, 0));
                            if ($image.parent.type === figure) {
                                view.dispatch(tr.setSelection(NodeSelection.create(doc, $image.before())));
                            }
                            return false;
                        },
                    },
                },
                appendTransaction(transactions, _, { tr }) {
                    if (transactions.some(({ docChanged }) => docChanged)) dropFiguresWithoutImage(tr);
                    const { selection } = tr;
                    if (selection instanceof NodeSelection && selection.$from.parent.type === figure) {
                        tr.setSelection(NodeSelection.create(tr.doc, selection.$from.before()));
                    }
                    return tr.docChanged || tr.selectionSet ? tr : null;
                },
            }),
        ];
    },
});

export const Figcaption = Node.create<{ placeholder: string }>({
    name: 'figcaption',
    content: 'inline*',
    isolating: true,
    addOptions: () => ({ placeholder: '' }),
    parseHTML: () => [{ tag: 'figcaption', context: 'figure/' }],
    renderHTML: ({ HTMLAttributes }) => ['figcaption', HTMLAttributes, 0],
    addKeyboardShortcuts() {
        return {
            // To the line below, which the figure may still lack.
            Enter: () =>
                this.editor.commands.command(({ tr, state, dispatch }) => {
                    if (tr.selection.$from.parent.type !== this.type) return false;
                    if (!dispatch) return true;
                    tr.deleteSelection();
                    const below = tr.selection.$from.after(-1);
                    const next = tr.doc.nodeAt(below);
                    const { paragraph } = state.schema.nodes;
                    if (next?.type !== paragraph || next.childCount > 0) tr.insert(below, paragraph.create());
                    tr.setSelection(TextSelection.create(tr.doc, below + 1)).scrollIntoView();
                    return true;
                }),
            // An empty caption goes, and the image stays.
            Backspace: () =>
                this.editor.commands.command(({ tr, dispatch }) => {
                    const { $from, empty } = tr.selection;
                    if (!empty || $from.parent.type !== this.type || $from.parent.childCount > 0) return false;
                    if (!dispatch) return true;
                    const at = $from.before(-1);
                    tr.replaceWith(at, $from.after(-1), $from.node(-1).firstChild!);
                    tr.setSelection(NodeSelection.create(tr.doc, at));
                    return true;
                }),
        };
    },
    // TipTap's placeholder leaves out what lies within a block.
    addProseMirrorPlugins() {
        const { editor, options, type } = this;
        return [
            new Plugin({
                props: {
                    decorations({ doc, selection: { $from } }) {
                        if (!editor.isEditable || $from.parent.type !== type || $from.parent.childCount > 0)
                            return null;
                        const shown = { 'data-placeholder': options.placeholder };
                        return DecorationSet.create(doc, [Decoration.node($from.before(), $from.after(), shown)]);
                    },
                },
            }),
        ];
    },
});

// A figure of anything else opens as what it holds.
function isCaptionedImage({ children }: HTMLElement): boolean {
    const [image, caption] = children;
    return (
        children.length === 2 &&
        image.matches('img[src]:not([src^="data:"]), img[data-id]') &&
        caption.matches('figcaption') &&
        !isBlankText(caption.textContent)
    );
}

// Where a block that goes into a caption parts it, or its image leaves, ProseMirror fills in an image that shows nothing.
function dropFiguresWithoutImage(tr: Transaction): void {
    const found: { node: ProseMirrorNode; pos: number }[] = [];
    tr.doc.descendants((node, pos) => {
        const image = node.firstChild;
        if (node.type.name === 'figure' && image?.type.name === 'image' && image.hasMarkup(image.type)) {
            found.push({ node, pos });
        }
        return !node.isTextblock;
    });
    for (const { node, pos } of found.reverse()) {
        const text = tr.doc.type.schema.nodes.paragraph.create(null, node.lastChild!.content);
        tr.replaceWith(pos, pos + node.nodeSize, text);
    }
}

// Gives the selected image a caption, or goes to the end of the one that it has.
export function captionImage(editor: Editor): void {
    editor
        .chain()
        .focus()
        .command(({ tr, state }) => {
            const { selection } = tr;
            if (!(selection instanceof NodeSelection)) return false;
            const { from, to, node } = selection;
            const isBare = node.type.name === 'image';
            const figure = isBare ? state.schema.nodes.figure.createAndFill(null, node) : node;
            if (figure?.type.name !== 'figure') return false;
            if (isBare) tr.replaceWith(from, to, figure);
            tr.setSelection(TextSelection.create(tr.doc, from + figure.nodeSize - 2)).scrollIntoView();
            return true;
        })
        .run();
}

// An image that the user gave a caption and wrote none for is stored as the image alone.
export function withoutBlankCaptions(node: ProseMirrorNode): ProseMirrorNode {
    if (node.isTextblock || node.isLeaf) return node;
    const children = node.children.map((child) =>
        child.type.name === 'figure' && isBlankCaption(child.lastChild)
            ? child.firstChild!
            : withoutBlankCaptions(child),
    );
    return children.some((child, index) => child !== node.child(index)) ? node.copy(Fragment.from(children)) : node;
}

function isBlankCaption(node: ProseMirrorNode | null): boolean {
    return (
        node?.type.name === 'figcaption' &&
        node.children.every((child) => (child.isText ? isBlankText(child.text ?? '') : child.type.name === 'hardBreak'))
    );
}

// A caption holds no block, so a block that goes in from there goes below its figure.
export function belowCaption({ $to }: Selection): number | undefined {
    return $to.parent.type.name === 'figcaption' ? $to.after(-1) : undefined;
}
