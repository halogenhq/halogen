import type { MergeTag, SelectOption } from '@halogenhq/core';
import { searchMentions } from '@halogenhq/core/rich-content';
import { Extension, type Editor } from '@tiptap/core';
import Mention from '@tiptap/extension-mention';
import { Plugin } from '@tiptap/pm/state';
import { ReplaceStep } from '@tiptap/pm/transform';
import type { EditorChange, TextEditorAdapter, TriggerDefinition } from '@ui-sdk/react/trigger-menu';

/** Whether the editor's Trigger Menu is open, which its extension reads to leave the menu's keys to it. */
export type TriggerMenuState = { open: boolean };

/** U+FFFC, which a Trigger Menu reads an inline node, such as a mention, as: one offset, as the node is one position. */
const TOKEN = '￼';

/** Whether UI SDK's Trigger Menu takes the key while it is open. */
const isMenuKey = (key: string) =>
    key === 'ArrowDown' || key === 'ArrowUp' || key === 'Enter' || key === 'Tab' || key === 'Escape';

/**
 * Leaves the keys of the open Trigger Menu to it, which hears them on the editor's element after ProseMirror: without
 * it, Enter would split the paragraph before the menu chose its item. The menu itself takes the key, so ProseMirror
 * only stands aside, and cancels nothing.
 */
export function triggerMenuKeys(menu: TriggerMenuState) {
    return Extension.create({
        name: 'triggerMenuKeys',
        addProseMirrorPlugins() {
            return [
                new Plugin({
                    props: {
                        handleDOMEvents: { keydown: (_view, event) => menu.open && isMenuKey(event.key) },
                    },
                }),
            ];
        },
    });
}

/**
 * The editor's `@` mentions: TipTap's mention node, as `<span data-type="mention" data-id data-label>`, which the
 * editor's Trigger Menu inserts as a token. Its own suggestion plugin is left out, since the menu suggests.
 */
export const MentionNode = Mention.extend({
    addProseMirrorPlugins() {
        return [];
    },
});

/**
 * The editor's merge tags, typed after `{{`: a `<span data-type="mergeTag" data-id="{name}">`, which shows its label in
 * braces, and which the application fills as it renders the content.
 */
export function mergeTagNode(tags: MergeTag[]) {
    const label = (name: string) => tags.find((tag) => tag.name === name)?.label ?? name;
    return MentionNode.extend({ name: 'mergeTag' }).configure({
        renderText: ({ node }) => `{{ ${label(node.attrs.id as string)} }}`,
        renderHTML: ({ node }) => [
            'span',
            { 'data-type': 'mergeTag', 'data-id': node.attrs.id as string },
            `{{ ${label(node.attrs.id as string)} }}`,
        ],
    });
}

/**
 * What the editor's Trigger Menu suggests: after `@`, the records that the server searches at the editor's `url`, and
 * after `{{`, the merge tags, matched by their label or name. Each inserts its node as a token.
 */
export function editorTriggers({
    url,
    mentions,
    mergeTags,
}: {
    url: string;
    mentions: boolean;
    mergeTags: MergeTag[];
}) {
    const triggers: TriggerDefinition[] = [];
    if (url && mentions) {
        triggers.push({
            char: '@',
            type: 'mention',
            items: async (query, { signal }) => {
                const options: SelectOption[] = await searchMentions(url, query, signal);
                return options.map((option) => ({ value: String(option.value), label: option.label }));
            },
        });
    }
    if (mergeTags.length > 0) {
        triggers.push({
            char: '{{',
            type: 'mergeTag',
            items: mergeTags.map((tag) => ({ value: tag.name, label: tag.label, keywords: [tag.name] })),
        });
    }
    return triggers;
}

/**
 * A Trigger Menu's adapter for a TipTap editor, whose text offsets are ProseMirror's positions within the paragraph
 * that holds the caret, an inline node such as a mention reading as one token character and the paragraph's start as a
 * line break. A replacement is one
 * transaction, so one step of the editor's undo, and a token becomes the node of its type. A transaction that the
 * editor didn't take from the user, such as a collaborator's or a value set from elsewhere, opens nothing.
 */
export function tiptapAdapter(editor: Editor): TextEditorAdapter {
    return {
        get element() {
            return editor.isDestroyed ? undefined : editor.view.dom;
        },
        textBefore: (length) => {
            const { $from } = editor.state.selection;
            const start = Math.max($from.start(), $from.pos - length);
            const text = editor.state.doc.textBetween(start, $from.pos, '\n', TOKEN);
            // The paragraph's start reads as a line break, as the start of a line does in a text box, so a trigger
            // there opens.
            return start === $from.start() && text.length < length
                ? { text: `\n${text}`, offset: start - 1 }
                : { text, offset: start };
        },
        // An editor whose view isn't mounted, as one in a hidden tab, holds no caret, and its view throws when read.
        selection: () => {
            if (editor.isDestroyed || !editor.view.hasFocus()) return null;
            const { from, to } = editor.state.selection;
            return { start: from, end: to };
        },
        rectAt: (offset) => {
            try {
                const { left, top, right, bottom } = editor.view.coordsAtPos(offset);
                return { x: left, y: top, width: right - left, height: bottom - top };
            } catch {
                return null;
            }
        },
        replace: (range, content) => {
            const nodes =
                typeof content === 'string'
                    ? content
                    : [
                          { type: content.type, attrs: { id: content.value, label: content.label } },
                          { type: 'text', text: ' ' },
                      ];
            if (nodes === '') editor.chain().focus().deleteRange({ from: range.start, to: range.end }).run();
            else editor.chain().focus().insertContentAt({ from: range.start, to: range.end }, nodes).run();
        },
        subscribe: (listener) => {
            const onTransaction = ({ transaction }: { transaction: Editor['state']['tr'] }) => {
                const user = transaction.getMeta('addToHistory') !== false && !transaction.getMeta('preventUpdate');
                for (const step of transaction.steps) {
                    if (!(step instanceof ReplaceStep)) continue;
                    const { content } = step.slice;
                    listener({
                        type: 'input',
                        inserted: content.textBetween(0, content.size, '\n', TOKEN),
                        range: { start: step.from, end: step.to },
                        user,
                    });
                }
                if (transaction.selectionSet || transaction.docChanged) listener({ type: 'selection' });
            };
            const onComposition = (event: CompositionEvent) =>
                listener({ type: event.type as Extract<EditorChange['type'], 'compositionstart' | 'compositionend'> });
            // The composition events come from the view's element, which exists only while the view is mounted: the
            // menu can subscribe before the editor's content mounts it, and a hidden tab unmounts it.
            let element: HTMLElement | undefined;
            const detach = () => {
                element?.removeEventListener('compositionstart', onComposition);
                element?.removeEventListener('compositionend', onComposition);
                element = undefined;
            };
            const attach = () => {
                detach();
                element = editor.view.dom;
                element.addEventListener('compositionstart', onComposition);
                element.addEventListener('compositionend', onComposition);
            };
            editor.on('transaction', onTransaction);
            editor.on('mount', attach);
            editor.on('unmount', detach);
            if (!editor.isDestroyed) attach();
            return () => {
                editor.off('transaction', onTransaction);
                editor.off('mount', attach);
                editor.off('unmount', detach);
                detach();
            };
        },
        composing: () => editor.view.composing,
        tokens: true,
    };
}
