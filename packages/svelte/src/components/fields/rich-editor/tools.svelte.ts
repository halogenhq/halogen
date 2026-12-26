import { sameJson, type MergeTag, type RichEditorBlock, type RichEditorTool, type TextColor } from '@halogenhq/core';
import { toolStates, type EditorPrompt, type RichTextToolStates } from '@halogenhq/core/rich-editor';
import type { Editor } from '@tiptap/core';
import { getContext, setContext, untrack } from 'svelte';

export type EditorTools = {
    readonly editor: Editor;
    readonly states: RichTextToolStates;
    // The key of the text's color at the cursor, or `''`.
    readonly color: string;
    readonly colors: TextColor[];
    readonly blocks: RichEditorBlock[];
    readonly mergeTags: MergeTag[];
    attach: () => void;
    insertBlock: (block: RichEditorBlock) => void;
    // Opens the prompt's popover from the tool that asks for it.
    ask: (prompt: EditorPrompt, anchor: HTMLElement) => void;
};

const TOOLS = Symbol('halogen-editor-tools');

type Offered = Pick<EditorTools, 'colors' | 'blocks' | 'mergeTags'> & { tools: RichEditorTool[] };
type Runs = Pick<EditorTools, 'attach' | 'insertBlock' | 'ask'>;

// What the toolbars and the menus below draw, which they show once there is an editor.
export function provideTools(editor: () => Editor | undefined, offered: () => Offered, runs: Runs): void {
    let state = $state.raw<ReturnType<typeof toolStates>>({ states: {}, color: '' });
    const shown = $derived(offered());
    $effect(() => {
        const current = editor();
        const { tools } = shown;
        if (!current) return;
        const read = () => {
            const next = toolStates(current, tools);
            if (!sameJson(next, state)) state = next;
        };
        untrack(read);
        current.on('transaction', read);
        return () => current.off('transaction', read);
    });
    setContext<EditorTools>(TOOLS, {
        ...runs,
        get editor() {
            return editor()!;
        },
        get states() {
            return state.states;
        },
        get color() {
            return state.color;
        },
        get colors() {
            return shown.colors;
        },
        get blocks() {
            return shown.blocks;
        },
        get mergeTags() {
            return shown.mergeTags;
        },
    });
}

export function useTools(): EditorTools {
    const tools = getContext<EditorTools | undefined>(TOOLS);
    if (!tools) throw new Error('A rich editor tool renders inside its toolbars');
    return tools;
}
