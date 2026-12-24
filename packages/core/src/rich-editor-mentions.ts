import { Extension, type Editor } from '@tiptap/core';
import Mention from '@tiptap/extension-mention';
import { Plugin } from '@tiptap/pm/state';
import { ReplaceStep } from '@tiptap/pm/transform';
import type { EditorChange, TextEditorAdapter, TriggerDefinition } from '@ui-sdk/core/trigger-menu';
import type { MergeTag, SelectOption } from './contract.gen';
import { searchMentions } from './rich-content';

// U+FFFC, which a Trigger Menu reads an inline node, such as a mention, as: one offset, as the node is one position.
const TOKEN = '￼';

// UI SDK's Trigger Menu takes these while it is open.
const isMenuKey = (key: string) =>
    key === 'ArrowDown' || key === 'ArrowUp' || key === 'Enter' || key === 'Tab' || key === 'Escape';

// The open Trigger Menu hears its keys on the editor's element after ProseMirror, which would split the paragraph on
// Enter before the menu chose its item. ProseMirror only stands aside and cancels nothing, as the menu takes the key.
export function triggerMenuKeys(isOpen: () => boolean): Extension {
    return Extension.create({
        name: 'triggerMenuKeys',
        addProseMirrorPlugins() {
            return [
                new Plugin({
                    props: {
                        handleDOMEvents: { keydown: (_view, event) => isOpen() && isMenuKey(event.key) },
                    },
                }),
            ];
        },
    });
}

// `<span data-type="mention" data-id data-label>`. TipTap's own suggestion plugin is left out, since the Trigger Menu
// suggests.
export const MentionNode = Mention.extend({
    addProseMirrorPlugins() {
        return [];
    },
});

// `<span data-type="mergeTag" data-id="{name}">`, which shows its label in braces, and which the application fills as
// it renders the content.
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

// After `@`, the records that the server searches at the editor's `url`, and after `{{`, the merge tags.
export function editorTriggers({
    url,
    mentions,
    mergeTags,
}: {
    url: string;
    mentions: boolean;
    mergeTags: MergeTag[];
}): TriggerDefinition[] {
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

// The text offsets are ProseMirror's positions within the paragraph that holds the caret, an inline node such as a
// mention reading as one token character and the paragraph's start as a line break. A replacement is one transaction,
// so one step of the editor's undo. A transaction that the editor didn't take from the user, such as a collaborator's
// or a value set from elsewhere, opens nothing.
export function editorAdapter(editor: Editor): TextEditorAdapter {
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
