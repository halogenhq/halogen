import type { MessageKey, RichEditorTool } from '@halogenhq/core';
import { MenuCheckboxItem } from '@ui-sdk/react/menu';
import { ToolbarButton } from '@ui-sdk/react/toolbar';
import { type RefObject } from 'react';
import { toolClassName } from '@/components/fields/editor-toolbar';
import { Icon } from '@/components/icon';
import {
    DropdownMenu,
    DropdownMenuCheckboxItem,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuRadioGroup,
    DropdownMenuRadioItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { TOOLS } from './tools';
import { keepSelection, useTools } from './tools-context';

/**
 * The tools of a dropdown or of the overflow menu, as menu items: with their labels beside their icons when `textual`,
 * or else as icons named for assistive technology and on hover. A tool that says whether its format is on is a
 * checkbox item.
 */
export function MenuTools({
    tools,
    textual,
    opener,
}: {
    tools: RichEditorTool[];
    textual: boolean;
    /** The menu's trigger, beside which the link's popover opens, since the menu closes as it does. */
    opener: RefObject<HTMLElement | null>;
}) {
    const t = useTranslator();
    const { editor, states, onAttach, openLink } = useTools();

    return (
        <>
            {tools.map((tool) => {
                if (tool === 'textColor') return <ColorItems key={tool} />;
                if (tool === 'customBlocks' || tool === 'mergeTags') return <InsertItems key={tool} tool={tool} />;
                const { icon: ToolIcon, label, run, isActive } = TOOLS[tool];
                const { active, available } = states[tool] ?? { active: false, available: true };
                const select = () => {
                    if (tool === 'attachFiles') onAttach();
                    else if (tool === 'link') {
                        if (opener.current) openLink(opener.current);
                    } else run?.(editor);
                };
                const content = textual ? (
                    <>
                        <ToolIcon aria-hidden="true" />
                        {t(label)}
                    </>
                ) : (
                    <ToolIcon aria-hidden="true" />
                );
                const named = textual ? {} : { 'aria-label': t(label), title: t(label) };
                if (isActive && tool !== 'link') {
                    if (!textual) {
                        return (
                            <MenuCheckboxItem
                                key={tool}
                                value={tool}
                                checked={active}
                                disabled={!available}
                                closeOnSelect
                                onCheckedChange={select}
                                className={iconItemClassName}
                                {...named}
                            >
                                {content}
                            </MenuCheckboxItem>
                        );
                    }
                    return (
                        <DropdownMenuCheckboxItem
                            key={tool}
                            value={tool}
                            checked={active}
                            disabled={!available}
                            closeOnSelect
                            onCheckedChange={select}
                        >
                            {content}
                        </DropdownMenuCheckboxItem>
                    );
                }
                return (
                    <DropdownMenuItem
                        key={tool}
                        disabled={!available}
                        onSelect={select}
                        className={textual ? undefined : iconItemClassName}
                        {...named}
                    >
                        {content}
                    </DropdownMenuItem>
                );
            })}
        </>
    );
}

/** The classes of a menu item that shows its tool's icon alone, as a cell of the dropdown's grid. */
const iconItemClassName =
    "flex size-(--control-h) cursor-default items-center justify-center rounded-md outline-hidden select-none data-checked:bg-inset data-checked:text-foreground data-disabled:pointer-events-none data-disabled:opacity-50 data-[highlighted]:bg-inset [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4";

/** The text color tool: a menu of the editor's colors and the default one, which shows the color of the selection. */

export function ColorMenu() {
    const t = useTranslator();
    const { states } = useTools();
    const { icon: ToolIcon, label } = TOOLS.textColor;

    return (
        <DropdownMenu>
            <ToolbarButton
                render={<DropdownMenuTrigger />}
                aria-label={t(label)}
                title={t(label)}
                data-active={states.textColor?.active || undefined}
                className={cn(toolClassName, 'data-active:bg-muted')}
                onMouseDown={keepSelection}
            >
                <ToolIcon aria-hidden="true" />
            </ToolbarButton>
            <DropdownMenuContent className="w-auto min-w-48">
                <ColorItems />
            </DropdownMenuContent>
        </DropdownMenu>
    );
}

/** The custom blocks tool or the merge tags tool: a menu of what it inserts. */
export function InsertMenu({ tool }: { tool: 'customBlocks' | 'mergeTags' }) {
    const t = useTranslator();
    const { icon: ToolIcon, label } = TOOLS[tool];

    return (
        <DropdownMenu>
            <ToolbarButton
                render={<DropdownMenuTrigger />}
                aria-label={t(label)}
                title={t(label)}
                className={toolClassName}
                onMouseDown={keepSelection}
            >
                <ToolIcon aria-hidden="true" />
            </ToolbarButton>
            <DropdownMenuContent className="w-auto min-w-48">
                <InsertItems tool={tool} />
            </DropdownMenuContent>
        </DropdownMenu>
    );
}

/** What the custom blocks tool or the merge tags tool inserts, as a group of menu items under the tool's label. */
function InsertItems({ tool }: { tool: 'customBlocks' | 'mergeTags' }) {
    const t = useTranslator();
    const { editor, blocks, onInsertBlock, mergeTags } = useTools();

    return (
        <DropdownMenuGroup>
            <DropdownMenuLabel>{t(TOOLS[tool].label)}</DropdownMenuLabel>
            {tool === 'customBlocks'
                ? blocks.map((block) => (
                      <DropdownMenuItem key={block.id} onSelect={() => onInsertBlock(block)}>
                          {block.icon && <Icon name={block.icon} aria-hidden="true" />}
                          {block.label}
                      </DropdownMenuItem>
                  ))
                : mergeTags.map((tag) => (
                      <DropdownMenuItem
                          key={tag.name}
                          onSelect={() =>
                              editor
                                  .chain()
                                  .focus()
                                  .insertContent([
                                      { type: 'mergeTag', attrs: { id: tag.name, label: tag.label } },
                                      { type: 'text', text: ' ' },
                                  ])
                                  .run()
                          }
                      >
                          {tag.label}
                      </DropdownMenuItem>
                  ))}
        </DropdownMenuGroup>
    );
}

/** The panel's names of the default colors, which the server sends without a label. */
const COLOR_LABELS: Record<string, MessageKey> = {
    red: 'forms.fields.editor.color_red',
    orange: 'forms.fields.editor.color_orange',
    amber: 'forms.fields.editor.color_amber',
    green: 'forms.fields.editor.color_green',
    teal: 'forms.fields.editor.color_teal',
    blue: 'forms.fields.editor.color_blue',
    violet: 'forms.fields.editor.color_violet',
    pink: 'forms.fields.editor.color_pink',
};

/** The colors of the text color tool, as a group of radio items, the default color first. */
function ColorItems() {
    const t = useTranslator();
    const { editor, color, colors } = useTools();

    return (
        <DropdownMenuGroup>
            <DropdownMenuLabel>{t('forms.fields.editor.text_color')}</DropdownMenuLabel>
            <DropdownMenuRadioGroup
                value={color}
                onValueChange={(next) => {
                    const chain = editor.chain().focus();
                    (next ? chain.setTextColor(next) : chain.unsetTextColor()).run();
                }}
            >
                <DropdownMenuRadioItem value="" closeOnSelect>
                    <span aria-hidden="true" className="size-3 rounded-full border border-border bg-foreground" />
                    {t('forms.fields.editor.remove_color')}
                </DropdownMenuRadioItem>
                {colors.map((option) => (
                    <DropdownMenuRadioItem key={option.name} value={option.name} closeOnSelect>
                        <span
                            aria-hidden="true"
                            className="size-3 rounded-full"
                            style={{ background: `light-dark(${option.color}, ${option.darkColor})` }}
                        />
                        {option.label ?? (COLOR_LABELS[option.name] ? t(COLOR_LABELS[option.name]) : option.name)}
                    </DropdownMenuRadioItem>
                ))}
            </DropdownMenuRadioGroup>
        </DropdownMenuGroup>
    );
}
