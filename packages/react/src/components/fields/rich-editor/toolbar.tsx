import type { RichEditorTool, RichEditorToolbarItem, ToolbarButtonGroup } from '@halogenhq/core';
import { NodeSelection } from '@tiptap/pm/state';
import { type Editor } from '@tiptap/react';
import { BubbleMenu } from '@tiptap/react/menus';
import { Toolbar, ToolbarButton, ToolbarSeparator } from '@ui-sdk/react/toolbar';
import { ChevronDownIcon, EllipsisIcon } from 'lucide-react';
import { Fragment, useLayoutEffect, useRef, useState, type RefObject } from 'react';
import { NameTip, SharedTips } from '@/components/patterns/tip';
import { ToolButton, toolClassName } from '@/components/fields/editor-toolbar';
import { Icon } from '@/components/icon';
import { InputGroupAddon } from '@/components/ui/input-group';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { ColorMenu, InsertMenu, MenuTools } from './toolbar-menus';
import { NODE_LABELS, TOOLS } from './tools';
import { keepSelection, useTools } from './tools-context';

const isGroup = (item: RichEditorToolbarItem): item is ToolbarButtonGroup => typeof item !== 'string';

// The schema lists a tool, or a dropdown's label with its tools, once each.
const itemKey = (item: RichEditorToolbarItem) => (isGroup(item) ? `${item.label}:${item.tools.join(',')}` : item);

const groupKey = (group: RichEditorToolbarItem[]) => group.map(itemKey).join(' ');

// With the dropdowns' tools.
export function toolsOf(groups: RichEditorToolbarItem[][]): RichEditorTool[] {
    return groups.flat().flatMap((item) => (isGroup(item) ? item.tools : [item]));
}

// A group that doesn't fit the toolbar's width moves into the overflow menu at its end, with every group after it. A
// `sticky` toolbar stays below the page's sticky layers (`--sticky-offset`) while the editor is in view.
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
    useStickyHeight(toolbar, sticky);

    return (
        <SharedTips>
            <InputGroupAddon
                align="block-start"
                data-editor-toolbar=""
                className={cn(
                    'border-b',
                    // Opaque, since it sticks over the text it scrolls past, on the surface the field shows.
                    sticky &&
                        'sticky top-(--sticky-offset) z-10 rounded-t-[inherit] bg-card in-data-halogen-modal:bg-popover in-data-halogen-sheet:bg-popover',
                )}
            >
                <Toolbar ref={toolbar} aria-label={label} className="flex min-w-0 flex-1 flex-nowrap items-center">
                    {groups.map((group, index) => (
                        <div
                            key={groupKey(group)}
                            data-group={index}
                            hidden={index >= visible}
                            className="flex shrink-0 items-center gap-0.5 pe-0.5"
                        >
                            {index > 0 && <ToolbarSeparator className="me-0.5 w-px self-stretch bg-border" />}
                            {group.map((item) =>
                                isGroup(item) ? (
                                    <ToolbarDropdown key={itemKey(item)} group={item} />
                                ) : (
                                    <ToolbarTool key={item} tool={item} />
                                ),
                            )}
                        </div>
                    ))}
                    {hidden.length > 0 && (
                        <div className="flex shrink-0 items-center gap-0.5">
                            {visible > 0 && <ToolbarSeparator className="me-0.5 w-px self-stretch bg-border" />}
                            <DropdownMenu>
                                <NameTip
                                    name={t('forms.fields.editor.more')}
                                    render={
                                        <ToolbarButton
                                            ref={more}
                                            render={<DropdownMenuTrigger />}
                                            className={toolClassName}
                                            onMouseDown={keepSelection}
                                        />
                                    }
                                >
                                    <EllipsisIcon aria-hidden="true" />
                                </NameTip>
                                <DropdownMenuContent className="w-auto min-w-48">
                                    {hidden.map((group, index) => (
                                        <Fragment key={groupKey(group)}>
                                            {index > 0 && <DropdownMenuSeparator />}
                                            {group.map((item) =>
                                                isGroup(item) ? (
                                                    <DropdownMenuGroup key={itemKey(item)}>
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
            </InputGroupAddon>
        </SharedTips>
    );
}

// The overflow menu takes the room of a tool. Each group's width is measured while it shows, and every group shows
// before the first measure.
function useVisibleGroups(toolbar: RefObject<HTMLDivElement | null>, count: number): number {
    const [visible, setVisible] = useState(count);
    const widths = useRef<number[]>([]);
    const menu = useRef(0);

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
            // A group that is hidden has no button to go by, so the last width that was seen stands.
            const more = element.querySelector(':scope > :not([data-group]) button') ?? element.querySelector('button');
            menu.current = more?.getBoundingClientRect().width || menu.current;
            let used = menu.current + 6;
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

function ToolbarTool({ tool }: { tool: RichEditorTool }) {
    const t = useTranslator();
    const { editor, states, onAttach, openLink } = useTools();
    const { icon: ToolIcon, label, keys, run, isActive } = TOOLS[tool];
    const { active, available } = states[tool] ?? { active: false, available: true };

    if (tool === 'textColor') return <ColorMenu />;
    if (tool === 'customBlocks' || tool === 'mergeTags') return <InsertMenu tool={tool} />;
    if (tool === 'link') {
        return (
            <NameTip
                name={t(label)}
                render={
                    <ToolbarButton
                        aria-pressed={active}
                        aria-haspopup="dialog"
                        className={toolClassName}
                        onMouseDown={keepSelection}
                        onClick={(event) => openLink(event.currentTarget)}
                    />
                }
            >
                <ToolIcon aria-hidden="true" />
            </NameTip>
        );
    }
    return (
        <ToolButton
            label={t(label)}
            keys={keys}
            pressed={isActive ? active : undefined}
            unavailable={!available}
            onClick={() => (tool === 'attachFiles' ? onAttach() : run?.(editor))}
        >
            <ToolIcon aria-hidden="true" />
        </ToolButton>
    );
}

// The trigger shows the dropdown's fixed icon, or the icon of its tool that is on where the cursor is, or else of its
// first tool.
function ToolbarDropdown({ group }: { group: ToolbarButtonGroup }) {
    const { states } = useTools();
    const shown = group.tools.find((tool) => states[tool]?.active) ?? group.tools[0];
    const ShownIcon = TOOLS[shown].icon;
    const trigger = useRef<HTMLButtonElement>(null);

    return (
        <DropdownMenu>
            <NameTip
                name={group.label}
                render={
                    <ToolbarButton
                        ref={trigger}
                        render={<DropdownMenuTrigger />}
                        className={cn(toolClassName, 'gap-0.5 px-1.5')}
                        onMouseDown={keepSelection}
                    />
                }
            >
                {group.icon ? <Icon name={group.icon} aria-hidden="true" /> : <ShownIcon aria-hidden="true" />}
                <ChevronDownIcon aria-hidden="true" className="size-3 text-muted-foreground" />
            </NameTip>
            <DropdownMenuContent
                className={cn('w-auto', group.textualButtons ? 'min-w-48' : 'grid min-w-0 grid-cols-4 gap-0.5')}
            >
                <MenuTools tools={group.tools} textual={!!group.textualButtons} opener={trigger} />
            </DropdownMenuContent>
        </DropdownMenu>
    );
}

// That the selection is in, or that it selects, such as an image.
function floatingNode(editor: Editor, nodes: string[]): { name: string; at: number } | undefined {
    const { selection } = editor.state;
    if (selection instanceof NodeSelection && nodes.includes(selection.node.type.name))
        return { name: selection.node.type.name, at: selection.from };
    const { $from } = selection;
    for (let depth = $from.depth; depth > 0; depth--) {
        const { name } = $from.node(depth).type;
        if (nodes.includes(name)) return { name, at: $from.before(depth) };
    }
    return undefined;
}

// A table's toolbar sits over the whole table, whose rows it would cover beside the cell that holds the cursor.
function floatingAnchor(editor: Editor, nodes: string[]) {
    const node = floatingNode(editor, nodes);
    const element = node?.name === 'table' ? editor.view.nodeDOM(node.at) : null;
    // The table's box is as wide as the editor, and its rows as their cells.
    return element instanceof Element ? (element.querySelector('tbody') ?? element) : null;
}

// A floating toolbar goes under its text where the space above it, down from the window's top, is the main toolbar's.
function belowToolbar(box: HTMLElement | null, node: string) {
    const toolbar = box?.querySelector('[data-editor-toolbar]');
    return {
        boundary: [],
        // Beside a narrow table, a toolbar covers no text.
        fallbackPlacements: node === 'table' ? ['right-start' as const, 'bottom-start' as const] : undefined,
        padding: { top: Math.max(0, toolbar?.getBoundingClientRect().bottom ?? 0) },
    };
}

// The innermost one shows where two nodes nest, such as a paragraph in a table. They render into `container`, outside
// the editor's clipped box.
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
            shouldShow={({ editor }) => editor.isEditable && floatingNode(editor, nodes)?.name === node}
            getReferencedVirtualElement={() => floatingAnchor(editor, nodes)}
            options={{ placement: 'top-start', offset: 8, flip: () => belowToolbar(container.current, node) }}
            className="z-20"
        >
            <SharedTips>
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
            </SharedTips>
        </BubbleMenu>
    ));
}

// A sticky toolbar gives the editor its height, which the content's blocks keep clear of as the browser moves the caret
// by itself, as an arrow key does (`editor-content`).
function useStickyHeight(toolbar: RefObject<HTMLDivElement | null>, sticky: boolean) {
    useLayoutEffect(() => {
        const element = toolbar.current?.parentElement;
        const box = element?.parentElement;
        if (!sticky || !element || !box) return;
        const observer = new ResizeObserver(() =>
            box.style.setProperty('--editor-toolbar-height', `${element.offsetHeight}px`),
        );
        observer.observe(element);
        return () => {
            observer.disconnect();
            box.style.removeProperty('--editor-toolbar-height');
        };
    }, [toolbar, sticky]);
}
