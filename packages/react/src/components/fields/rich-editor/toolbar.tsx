import type {
    MergeTag,
    MessageKey,
    RichEditorBlock,
    RichEditorTool,
    RichEditorToolbarItem,
    TextColor,
    ToolbarButtonGroup,
} from '@halogenhq/core';
import { NodeSelection } from '@tiptap/pm/state';
import { useEditorState, type Editor } from '@tiptap/react';
import { BubbleMenu } from '@tiptap/react/menus';
import { MenuCheckboxItem } from '@ui-sdk/react/menu';
import { Toolbar, ToolbarButton, ToolbarSeparator } from '@ui-sdk/react/toolbar';
import { cn } from 'cn';
import { ChevronDownIcon, EllipsisIcon } from 'lucide-react';
import {
    createContext,
    Fragment,
    use,
    useLayoutEffect,
    useRef,
    useState,
    type MouseEvent,
    type ReactNode,
    type RefObject,
} from 'react';
import { ToolButton, toolClassName } from '@/components/fields/editor-toolbar';
import { Icon } from '@/components/icon';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuCheckboxItem,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuRadioGroup,
    DropdownMenuRadioItem,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Input } from '@/components/ui/input';
import { Popover, PopoverContent } from '@/components/ui/popover';
import { useTranslator } from '@/lib/i18n';
import { NODE_LABELS, TOOLS, toolState } from './tools';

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

function useTools(): ToolsContextValue {
    const tools = use(ToolsContext);
    if (!tools) throw new Error('A rich editor tool renders inside its toolbars');
    return tools;
}

const isGroup = (item: RichEditorToolbarItem): item is ToolbarButtonGroup => typeof item !== 'string';

/** Keeps the editor's selection, which a press on a tool would otherwise move the focus away from. */
const keepSelection = (event: MouseEvent) => event.preventDefault();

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

/** Every tool that `groups` hold, dropdowns' included. */
export function toolsOf(groups: RichEditorToolbarItem[][]): RichEditorTool[] {
    return groups.flat().flatMap((item) => (isGroup(item) ? item.tools : [item]));
}

/**
 * The toolbar of `groups`, one tab stop whose items the arrow keys move between. A group that doesn't fit the
 * toolbar's width moves into the overflow menu at its end, with every group after it. Unless `sticky` is off, the
 * toolbar stays at the top of the view, under the page's top bar, while the editor is in it.
 */
export function RichEditorToolbar({
    groups,
    label,
    sticky,
}: {
    groups: RichEditorToolbarItem[][];
    label: string;
    sticky: boolean;
}) {
    const t = useTranslator();
    const toolbar = useRef<HTMLDivElement>(null);
    const more = useRef<HTMLButtonElement>(null);
    const visible = useVisibleGroups(toolbar, groups.length);
    const hidden = groups.slice(visible);

    return (
        <Toolbar
            ref={toolbar}
            aria-label={label}
            className={cn(
                'flex min-w-0 flex-nowrap items-center border-b border-input bg-background p-1',
                sticky && 'sticky top-topbar z-sticky',
            )}
        >
            {groups.map((group, index) => (
                <div
                    key={index}
                    data-group={index}
                    hidden={index >= visible}
                    className="flex shrink-0 items-center gap-0.5 pe-0.5"
                >
                    {index > 0 && <ToolbarSeparator className="me-0.5 w-px self-stretch bg-border" />}
                    {group.map((item, position) =>
                        isGroup(item) ? (
                            <ToolbarDropdown key={position} group={item} />
                        ) : (
                            <ToolbarTool key={item} tool={item} />
                        ),
                    )}
                </div>
            ))}
            {hidden.length > 0 && (
                <div className="flex shrink-0 items-center gap-0.5">
                    <ToolbarSeparator className="me-0.5 w-px self-stretch bg-border" />
                    <DropdownMenu>
                        <ToolbarButton
                            ref={more}
                            render={<DropdownMenuTrigger />}
                            aria-label={t('forms.fields.editor.more')}
                            title={t('forms.fields.editor.more')}
                            className={toolClassName}
                            onMouseDown={keepSelection}
                        >
                            <EllipsisIcon aria-hidden="true" />
                        </ToolbarButton>
                        <DropdownMenuContent className="w-auto min-w-48">
                            {hidden.map((group, index) => (
                                <Fragment key={index}>
                                    {index > 0 && <DropdownMenuSeparator />}
                                    {group.map((item, position) =>
                                        isGroup(item) ? (
                                            <DropdownMenuGroup key={position}>
                                                <DropdownMenuLabel>{item.label}</DropdownMenuLabel>
                                                <MenuTools tools={item.tools} textual opener={more} />
                                            </DropdownMenuGroup>
                                        ) : (
                                            <MenuTools key={item} tools={[item]} textual opener={more} />
                                        ),
                                    )}
                                </Fragment>
                            ))}
                        </DropdownMenuContent>
                    </DropdownMenu>
                </div>
            )}
        </Toolbar>
    );
}

/**
 * How many of the toolbar's `count` groups fit its width, the rest going into the overflow menu, which takes the room of
 * a tool. Each group's width is measured while it shows, and every group shows before the first measure.
 */
function useVisibleGroups(toolbar: RefObject<HTMLDivElement | null>, count: number): number {
    const [visible, setVisible] = useState(count);
    const widths = useRef<number[]>([]);

    useLayoutEffect(() => {
        const element = toolbar.current;
        if (!element) return;
        const measure = () => {
            for (const group of element.querySelectorAll<HTMLElement>(':scope > [data-group]:not([hidden])')) {
                widths.current[Number(group.dataset.group)] = group.getBoundingClientRect().width;
            }
            const style = getComputedStyle(element);
            const room =
                element.clientWidth -
                (parseFloat(style.paddingInlineStart) || 0) -
                (parseFloat(style.paddingInlineEnd) || 0);
            const sizes = Array.from({ length: count }, (_, index) => widths.current[index] ?? 0);
            if (sizes.reduce((sum, width) => sum + width, 0) <= room) {
                setVisible(count);
                return;
            }
            const tool = element.querySelector('button')?.getBoundingClientRect().width ?? 0;
            let used = tool + 4;
            let fits = 0;
            while (fits < count && used + sizes[fits] <= room) used += sizes[fits++];
            setVisible(fits);
        };
        const observer = new ResizeObserver(measure);
        observer.observe(element);
        measure();
        return () => observer.disconnect();
    }, [toolbar, count]);

    return visible;
}

/** A tool of a toolbar: a toggle or a button, or for the link and the text color, the control that opens theirs. */
function ToolbarTool({ tool }: { tool: RichEditorTool }) {
    const t = useTranslator();
    const { editor, states, onAttach, openLink } = useTools();
    const { icon: ToolIcon, label, run, isActive } = TOOLS[tool];
    const { active, available } = states[tool] ?? { active: false, available: true };

    if (tool === 'textColor') return <ColorMenu />;
    if (tool === 'customBlocks' || tool === 'mergeTags') return <InsertMenu tool={tool} />;
    if (tool === 'link') {
        return (
            <ToolbarButton
                aria-label={t(label)}
                title={t(label)}
                aria-pressed={active}
                aria-haspopup="dialog"
                className={toolClassName}
                onMouseDown={keepSelection}
                onClick={(event) => openLink(event.currentTarget)}
            >
                <ToolIcon aria-hidden="true" />
            </ToolbarButton>
        );
    }
    return (
        <ToolButton
            label={t(label)}
            pressed={isActive ? active : undefined}
            unavailable={!available}
            onClick={() => (tool === 'attachFiles' ? onAttach() : run?.(editor))}
        >
            <ToolIcon aria-hidden="true" />
        </ToolButton>
    );
}

/**
 * A dropdown of the toolbar, whose trigger shows its fixed icon, or the icon of its tool that is on where the cursor
 * is, or else of its first tool.
 */
function ToolbarDropdown({ group }: { group: ToolbarButtonGroup }) {
    const { states } = useTools();
    const shown = group.tools.find((tool) => states[tool]?.active) ?? group.tools[0];
    const ShownIcon = TOOLS[shown].icon;
    const trigger = useRef<HTMLButtonElement>(null);

    return (
        <DropdownMenu>
            <ToolbarButton
                ref={trigger}
                render={<DropdownMenuTrigger />}
                aria-label={group.label}
                title={group.label}
                className={cn(toolClassName, 'gap-0.5 px-1.5')}
                onMouseDown={keepSelection}
            >
                {group.icon ? <Icon name={group.icon} aria-hidden="true" /> : <ShownIcon aria-hidden="true" />}
                <ChevronDownIcon aria-hidden="true" className="size-3 text-muted-foreground" />
            </ToolbarButton>
            <DropdownMenuContent
                className={cn('w-auto', group.textualButtons ? 'min-w-48' : 'grid min-w-0 grid-cols-4 gap-0.5')}
            >
                <MenuTools tools={group.tools} textual={!!group.textualButtons} opener={trigger} />
            </DropdownMenuContent>
        </DropdownMenu>
    );
}

/**
 * The tools of a dropdown or of the overflow menu, as menu items: with their labels beside their icons when `textual`,
 * or else as icons named for assistive technology and on hover. A tool that says whether its format is on is a
 * checkbox item.
 */
function MenuTools({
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
function ColorMenu() {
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
function InsertMenu({ tool }: { tool: 'customBlocks' | 'mergeTags' }) {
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

/**
 * The popover that sets the selection's link, or removes it, beside the control that opened it. It holds a form, so it
 * renders through `container` into the page's body, outside the form that holds the editor, as UI SDK documents.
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
    const apply = (next: string) => {
        const chain = editor.chain().focus().extendMarkRange('link');
        (next.trim() === '' ? chain.unsetLink() : chain.setLink({ href: next.trim() })).run();
        onClose();
    };

    return (
        <Popover open onOpenChange={(open) => !open && onClose()}>
            <PopoverContent anchor={link.anchor} finalFocus={link.anchor} align="start" container={document.body}>
                <form
                    className="flex flex-col gap-2"
                    onSubmit={(event) => {
                        event.preventDefault();
                        event.stopPropagation();
                        apply(link.href);
                    }}
                >
                    <Input
                        type="url"
                        inputMode="url"
                        aria-label={t('forms.fields.editor.link_url')}
                        value={link.href}
                        onChange={(event) => onHrefChange(event.target.value)}
                    />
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

/** The innermost of `nodes` that the selection is in, or that it selects, such as an image. */
function floatingNode(editor: Editor, nodes: string[]): string | undefined {
    const { selection } = editor.state;
    if (selection instanceof NodeSelection && nodes.includes(selection.node.type.name)) return selection.node.type.name;
    const { $from } = selection;
    for (let depth = $from.depth; depth > 0; depth--) {
        const name = $from.node(depth).type.name;
        if (nodes.includes(name)) return name;
    }
    return undefined;
}

/**
 * The floating toolbars, each beside the selection while it is in its node, the innermost one showing where two
 * nodes nest, such as a paragraph in a table. They render into `container`, outside the editor's clipped box.
 */
export function FloatingToolbars({
    editor,
    toolbars,
    container,
}: {
    editor: Editor;
    toolbars: Record<string, RichEditorTool[]>;
    container: RefObject<HTMLElement | null>;
}) {
    const t = useTranslator();
    const nodes = Object.keys(toolbars);

    return nodes.map((node) => (
        <BubbleMenu
            key={node}
            editor={editor}
            pluginKey={`halogenFloatingToolbar-${node}`}
            appendTo={() => container.current ?? document.body}
            shouldShow={({ editor }) => editor.isEditable && floatingNode(editor, nodes) === node}
            options={{ placement: 'top-start', offset: 8 }}
            className="z-20"
        >
            <Toolbar
                aria-label={t('forms.fields.editor.floating_toolbar', {
                    node: NODE_LABELS[node] ? t(NODE_LABELS[node]) : node,
                })}
                className="flex items-center gap-0.5 rounded-lg border border-border bg-popover p-1 shadow-md"
            >
                {toolbars[node].map((tool) => (
                    <ToolbarTool key={tool} tool={tool} />
                ))}
            </Toolbar>
        </BubbleMenu>
    ));
}
