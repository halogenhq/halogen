import type { MergeTag, RichEditorBlock, RichEditorTool, TextColor } from '@halogenhq/core';
import { useEditorState, type Editor } from '@tiptap/react';
import { createContext, use, useId, useRef, useState, type MouseEvent, type ReactNode } from 'react';
import { Button } from '@/components/ui/button';
import { Field, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Popover, PopoverContent } from '@/components/ui/popover';
import { useTranslator } from '@/lib/i18n';
import { toolState } from './tools';

type ToolStates = Record<string, { active: boolean; available: boolean }>;

/** What every tool of the editor's toolbars reads: the editor, its tools' states, its colors and its controls. */
type ToolsContextValue = {
    editor: Editor;
    states: ToolStates;
    /** The key of the color of the text where the cursor is, or `''`. */
    color: string;
    colors: TextColor[];
    onAttach: () => void;
    /** The custom blocks that the custom blocks tool inserts, each through its modal. */
    blocks: RichEditorBlock[];
    onInsertBlock: (block: RichEditorBlock) => void;
    mergeTags: MergeTag[];
    /** Opens the link's popover beside `anchor`. */
    openLink: (anchor: HTMLElement) => void;
};

const ToolsContext = createContext<ToolsContextValue | null>(null);

export function useTools(): ToolsContextValue {
    const tools = use(ToolsContext);
    if (!tools) throw new Error('A rich editor tool renders inside its toolbars');
    return tools;
}

/** Keeps the editor's selection, which a press on a tool would otherwise move the focus away from. */
export const keepSelection = (event: MouseEvent) => event.preventDefault();

/**
 * Holds the state of the editor's tools for its toolbars, and the popover that edits a link, which the link tool opens
 * from the toolbar, a dropdown, the overflow menu or a floating toolbar alike.
 */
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
    const [link, setLink] = useState<{ anchor: HTMLElement; href: string }>();
    const openLink = (anchor: HTMLElement) =>
        setLink({ anchor, href: (editor.getAttributes('link').href as string | undefined) ?? '' });

    return (
        <ToolsContext value={{ editor, states, color, colors, onAttach, blocks, onInsertBlock, mergeTags, openLink }}>
            {children}
            {link && (
                <LinkPopover
                    editor={editor}
                    link={link}
                    active={states.link?.active ?? false}
                    onHrefChange={(href) => setLink({ ...link, href })}
                    onClose={() => setLink(undefined)}
                />
            )}
        </ToolsContext>
    );
}

/**
 * The popover that sets the selection's link, or removes it, beside the control that opened it. It holds a form, so it
 * renders through `container` into the page's body, outside the form that holds the editor, as UI SDK documents, and
 * as its form pattern has it, the focus starts on the address, whose label shows.
 */
function LinkPopover({
    editor,
    link,
    active,
    onHrefChange,
    onClose,
}: {
    editor: Editor;
    link: { anchor: HTMLElement; href: string };
    active: boolean;
    onHrefChange: (href: string) => void;
    onClose: () => void;
}) {
    const t = useTranslator();
    const id = useId();
    const address = useRef<HTMLInputElement>(null);
    const apply = (next: string) => {
        const chain = editor.chain().focus().extendMarkRange('link');
        (next.trim() === '' ? chain.unsetLink() : chain.setLink({ href: next.trim() })).run();
        onClose();
    };

    return (
        <Popover open onOpenChange={(open) => !open && onClose()}>
            <PopoverContent
                anchor={link.anchor}
                initialFocus={() => address.current}
                finalFocus={link.anchor}
                align="start"
                container={document.body}
            >
                <form
                    className="flex flex-col gap-2"
                    onSubmit={(event) => {
                        event.preventDefault();
                        event.stopPropagation();
                        apply(link.href);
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
                            value={link.href}
                            onChange={(event) => onHrefChange(event.target.value)}
                        />
                    </Field>
                    <div className="flex justify-end gap-2">
                        {active && (
                            <Button type="button" variant="ghost" size="sm" onClick={() => apply('')}>
                                {t('forms.fields.editor.unlink')}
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
