import type { MergeTag, RichEditorBlock, RichEditorTool, TextColor } from '@halogenhq/core';
import { toolStates, type EditorPrompt, type RichTextToolStates } from '@halogenhq/core/rich-editor';
import { useEditorState, type Editor } from '@tiptap/react';
import { createPopoverController, type PopoverController } from '@ui-sdk/react/popover';
import { createContext, use, useId, useRef, useState, type MouseEvent, type ReactNode } from 'react';
import { Button } from '@/components/patterns/button';
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Popover, PopoverContent } from '@/components/ui/popover';
import { useTranslator } from '@/lib/i18n';

type ToolsContextValue = {
    editor: Editor;
    states: RichTextToolStates;
    // The key of the text's color at the cursor, or `''`.
    color: string;
    colors: TextColor[];
    onAttach: () => void;
    blocks: RichEditorBlock[];
    onInsertBlock: (block: RichEditorBlock) => void;
    mergeTags: MergeTag[];
    // Opens the prompt's popover from the tool that asks for it.
    ask: (prompt: EditorPrompt, anchor: HTMLElement) => void;
};

const ToolsContext = createContext<ToolsContextValue | null>(null);

export function useTools(): ToolsContextValue {
    const tools = use(ToolsContext);
    if (!tools) throw new Error('A rich editor tool renders inside its toolbars');
    return tools;
}

// A press on a tool would otherwise move the focus away from the editor's selection.
export const keepSelection = (event: MouseEvent) => event.preventDefault();

type Asked = { prompt: EditorPrompt; anchor: HTMLElement; text: string; isRemovable: boolean };

// The tools open one popover from the toolbar, a dropdown, the overflow menu or a floating toolbar alike.
export function ToolsProvider({
    editor,
    tools,
    colors,
    onAttach,
    blocks,
    onInsertBlock,
    mergeTags,
    children,
}: {
    editor: Editor;
    tools: RichEditorTool[];
    colors: TextColor[];
    onAttach: () => void;
    blocks: RichEditorBlock[];
    onInsertBlock: (block: RichEditorBlock) => void;
    mergeTags: MergeTag[];
    children: ReactNode;
}) {
    const { states, color } = useEditorState({
        editor,
        selector: ({ editor }) => toolStates(editor, tools),
    });
    const [popover] = useState(() => createPopoverController());
    const [asked, setAsked] = useState<Asked>();
    // Opened from code rather than rendered open, so that the popover moves the focus to its text.
    const ask = (prompt: EditorPrompt, anchor: HTMLElement) => {
        const text = prompt.read(editor);
        setAsked({ prompt, anchor, text, isRemovable: !!prompt.remove && text !== '' });
        void popover.open({ anchor });
    };

    return (
        <ToolsContext value={{ editor, states, color, colors, onAttach, blocks, onInsertBlock, mergeTags, ask }}>
            {children}
            <PromptPopover
                editor={editor}
                controller={popover}
                asked={asked}
                onTextChange={(text) => setAsked(asked && { ...asked, text })}
            />
        </ToolsContext>
    );
}

// Holds a form, so it renders through `container` into the page's body, outside the form that holds the editor.
function PromptPopover({
    editor,
    controller,
    asked,
    onTextChange,
}: {
    editor: Editor;
    controller: PopoverController;
    asked: Asked | undefined;
    onTextChange: (text: string) => void;
}) {
    const t = useTranslator();
    const id = useId();
    const input = useRef<HTMLInputElement>(null);
    const apply = (text: string) => {
        asked?.prompt.write(editor, text);
        controller.close();
    };
    const { name, label, help, placeholder, type, remove } = asked?.prompt ?? {};

    return (
        <Popover controller={controller}>
            <PopoverContent
                aria-label={name && t(name)}
                initialFocus={() => input.current}
                finalFocus={asked?.anchor}
                align="start"
                container={document.body}
            >
                <form
                    className="flex flex-col gap-2"
                    onSubmit={(event) => {
                        event.preventDefault();
                        event.stopPropagation();
                        apply(asked?.text ?? '');
                    }}
                >
                    <Field>
                        <FieldLabel htmlFor={id}>{label && t(label)}</FieldLabel>
                        <Input
                            ref={input}
                            id={id}
                            type={type}
                            inputMode={type}
                            placeholder={placeholder && t(placeholder)}
                            aria-describedby={help && `${id}-help`}
                            value={asked?.text ?? ''}
                            onChange={(event) => onTextChange(event.target.value)}
                            className="h-8"
                        />
                        {help && <FieldDescription id={`${id}-help`}>{t(help)}</FieldDescription>}
                    </Field>
                    <div className="flex justify-end gap-2">
                        {asked?.isRemovable && remove && (
                            <Button type="button" variant="ghost" size="sm" onClick={() => apply('')}>
                                {t(remove)}
                            </Button>
                        )}
                        <Button type="submit" size="sm">
                            {t('forms.fields.editor.apply')}
                        </Button>
                    </div>
                </form>
            </PopoverContent>
        </Popover>
    );
}
