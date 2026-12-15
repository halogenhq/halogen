import {
    trim,
    colorClass,
    type MergeTag,
    type RichEditorBlock,
    type RichEditorTool,
    type TextColor,
} from '@halogenhq/core';
import { useEditorState, type Editor } from '@tiptap/react';
import { createPopoverController, type PopoverController } from '@ui-sdk/react/popover';
import { createContext, use, useId, useRef, useState, type MouseEvent, type ReactNode } from 'react';
import { fieldSurface } from '@/components/fields/control-state';
import { Button } from '@/components/ui/button';
import { Field, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Popover, PopoverContent } from '@/components/ui/popover';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { toolState } from './tools';

type ToolStates = Record<string, { active: boolean; available: boolean }>;

type ToolsContextValue = {
    editor: Editor;
    states: ToolStates;
    // The key of the text's color at the cursor, or `''`.
    color: string;
    colors: TextColor[];
    onAttach: () => void;
    blocks: RichEditorBlock[];
    onInsertBlock: (block: RichEditorBlock) => void;
    mergeTags: MergeTag[];
    openLink: (anchor: HTMLElement) => void;
};

const ToolsContext = createContext<ToolsContextValue | null>(null);

export function useTools(): ToolsContextValue {
    const tools = use(ToolsContext);
    if (!tools) throw new Error('A rich editor tool renders inside its toolbars');
    return tools;
}

// A press on a tool would otherwise move the focus away from the editor's selection.
export const keepSelection = (event: MouseEvent) => event.preventDefault();

// The link tool opens one popover from the toolbar, a dropdown, the overflow menu or a floating toolbar alike.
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
        selector: ({ editor }) => ({
            states: Object.fromEntries(tools.map((tool) => [tool, toolState(editor, tool)])) as ToolStates,
            color: (editor.getAttributes('textColor')['data-color'] as string | undefined) ?? '',
        }),
    });
    const [popover] = useState(() => createPopoverController());
    const [link, setLink] = useState<{ anchor: HTMLElement; href: string }>();
    // Opened from code rather than rendered open, so that the popover moves the focus to its address.
    const openLink = (anchor: HTMLElement) => {
        setLink({ anchor, href: (editor.getAttributes('link').href as string | undefined) ?? '' });
        void popover.open({ anchor });
    };

    return (
        <ToolsContext value={{ editor, states, color, colors, onAttach, blocks, onInsertBlock, mergeTags, openLink }}>
            {children}
            <LinkPopover
                editor={editor}
                controller={popover}
                link={link}
                active={states.link?.active ?? false}
                onHrefChange={(href) => setLink(link && { ...link, href })}
            />
        </ToolsContext>
    );
}

// Holds a form, so it renders through `container` into the page's body, outside the form that holds the editor.
function LinkPopover({
    editor,
    controller,
    link,
    active,
    onHrefChange,
}: {
    editor: Editor;
    controller: PopoverController;
    link: { anchor: HTMLElement; href: string } | undefined;
    active: boolean;
    onHrefChange: (href: string) => void;
}) {
    const t = useTranslator();
    const id = useId();
    const address = useRef<HTMLInputElement>(null);
    const apply = (next: string) => {
        const chain = editor.chain().focus().extendMarkRange('link');
        const href = trim(next);
        (href === '' ? chain.unsetLink() : chain.setLink({ href })).run();
        controller.close();
    };

    return (
        <Popover controller={controller}>
            <PopoverContent
                initialFocus={() => address.current}
                finalFocus={link?.anchor}
                align="start"
                container={document.body}
            >
                <form
                    className="flex flex-col gap-2"
                    onSubmit={(event) => {
                        event.preventDefault();
                        event.stopPropagation();
                        apply(link?.href ?? '');
                    }}
                >
                    <Field>
                        <FieldLabel htmlFor={id}>{t('forms.fields.editor.link_url')}</FieldLabel>
                        <Input
                            ref={address}
                            id={id}
                            type="url"
                            inputMode="url"
                            placeholder={t('forms.fields.editor.link_placeholder')}
                            value={link?.href ?? ''}
                            onChange={(event) => onHrefChange(event.target.value)}
                            className={cn('h-control', fieldSurface)}
                        />
                    </Field>
                    <div className="flex justify-end gap-2">
                        {active && (
                            <Button type="button" variant="ghost" size="sm" onClick={() => apply('')}>
                                {t('forms.fields.editor.unlink')}
                            </Button>
                        )}
                        <Button type="submit" size="sm" className={cn('h-control-sm', colorClass('primary', 'solid'))}>
                            {t('forms.fields.editor.apply')}
                        </Button>
                    </div>
                </form>
            </PopoverContent>
        </Popover>
    );
}
