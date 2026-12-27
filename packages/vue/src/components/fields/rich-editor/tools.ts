import { sameJson, type MergeTag, type RichEditorBlock, type RichEditorTool, type TextColor } from '@halogenhq/core';
import { toolStates, type EditorPrompt, type RichTextToolStates } from '@halogenhq/core/rich-editor';
import type { Editor } from '@tiptap/vue-3';
import { computed, inject, provide, shallowRef, watch, type InjectionKey } from 'vue';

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

const TOOLS: InjectionKey<EditorTools> = Symbol('halogen-editor-tools');

type Offered = Pick<EditorTools, 'colors' | 'blocks' | 'mergeTags'> & { tools: RichEditorTool[] };
type Runs = Pick<EditorTools, 'attach' | 'insertBlock' | 'ask'>;

// What the toolbars and the menus below draw, which they show once there is an editor.
export function provideTools(editor: () => Editor | undefined, offered: () => Offered, runs: Runs) {
    const state = shallowRef<ReturnType<typeof toolStates>>({ states: {}, color: '' });
    const tools = computed(() => offered().tools);
    watch(
        [editor, tools],
        ([current, shown], _, onCleanup) => {
            if (!current) return;
            const read = () => {
                const next = toolStates(current, shown);
                if (!sameJson(next, state.value)) state.value = next;
            };
            read();
            current.on('transaction', read);
            onCleanup(() => current.off('transaction', read));
        },
        { immediate: true, flush: 'post' },
    );
    provide(TOOLS, {
        ...runs,
        get editor() {
            return editor()!;
        },
        get states() {
            return state.value.states;
        },
        get color() {
            return state.value.color;
        },
        get colors() {
            return offered().colors;
        },
        get blocks() {
            return offered().blocks;
        },
        get mergeTags() {
            return offered().mergeTags;
        },
    });
}

export function useTools(): EditorTools {
    const tools = inject(TOOLS, null);
    if (!tools) throw new Error('A rich editor tool renders inside its toolbars');
    return tools;
}
