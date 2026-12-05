import { Toggle } from '@ui-sdk/react/toggle';
import { Toolbar, ToolbarButton, ToolbarSeparator } from '@ui-sdk/react/toolbar';
import { cn } from 'cn';
import { Fragment, type MouseEvent, type ReactNode } from 'react';
import { toggleVariants } from '@/components/ui/toggle';

/**
 * An editor's toolbar: `groups` of tools, which `renderTool` renders, set apart by separators. UI SDK's toolbar makes it
 * one tab stop, the tool last focused, whose neighbours the arrow keys, Home and End reach.
 */
export function EditorToolbar<T extends string>({
    groups,
    label,
    renderTool,
}: {
    groups: T[][];
    label: string;
    renderTool: (tool: T) => ReactNode;
}) {
    return (
        <Toolbar
            aria-label={label}
            className="flex flex-wrap items-center gap-x-0.5 gap-y-1 border-b border-input-border p-1"
        >
            {groups.map((group, index) => (
                <Fragment key={index}>
                    {index > 0 && <ToolbarSeparator className="mx-0.5 w-px self-stretch bg-border" />}
                    {group.map(renderTool)}
                </Fragment>
            ))}
        </Toolbar>
    );
}

/** The classes of a tool's button, which shows dimmed while it is unavailable. */
export const toolClassName = cn(toggleVariants({ size: 'sm' }), 'aria-disabled:opacity-50');

/** Keeps the editor's selection, which a press on a tool would otherwise move the focus away from. */
const keepSelection = (event: MouseEvent) => event.preventDefault();

/**
 * A tool of the toolbar: a toggle while it says whether its format is on, or else a button. One that is unavailable,
 * such as undo with nothing to undo, stays focusable, as a toolbar's items do.
 */
export function ToolButton({
    label,
    pressed,
    unavailable,
    onClick,
    children,
}: {
    label: string;
    pressed?: boolean;
    unavailable?: boolean;
    onClick: () => void;
    children: ReactNode;
}) {
    const props = {
        'aria-label': label,
        title: label,
        disabled: unavailable,
        className: toolClassName,
        onMouseDown: keepSelection,
    };
    if (pressed !== undefined) {
        return (
            <Toggle {...props} pressed={pressed} onPressedChange={onClick}>
                {children}
            </Toggle>
        );
    }
    return (
        <ToolbarButton {...props} onClick={onClick}>
            {children}
        </ToolbarButton>
    );
}
