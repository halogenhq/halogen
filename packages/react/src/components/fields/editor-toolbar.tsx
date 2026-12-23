import { Toggle } from '@ui-sdk/react/toggle';
import { Toolbar, ToolbarButton, ToolbarSeparator } from '@ui-sdk/react/toolbar';
import { Fragment, type MouseEvent, type ReactNode } from 'react';
import { NameTip, SharedTips } from '@/components/patterns/tip';
import { toggleVariants } from '@/components/ui/toggle';
import { cn } from '@/lib/cn';

// UI SDK's toolbar is one tab stop, the tool last focused.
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
        <SharedTips>
            <Toolbar
                aria-label={label}
                className="flex flex-wrap items-center gap-x-0.5 gap-y-1 border-b border-border p-1"
            >
                {groups.map((group, index) => (
                    <Fragment key={index}>
                        {index > 0 && <ToolbarSeparator className="mx-0.5 w-px self-stretch bg-border" />}
                        {group.map(renderTool)}
                    </Fragment>
                ))}
            </Toolbar>
        </SharedTips>
    );
}

// Dimmed while the tool is unavailable. On a coarse pointer a tool is a target high, and keeps its width, at which a
// phone's toolbar still shows its first group of tools.
export const toolClassName = cn(toggleVariants({ size: 'sm' }), 'aria-disabled:opacity-50 pointer-coarse:h-control');

// A press on a tool would otherwise move the focus away from the editor's selection.
const keepSelection = (event: MouseEvent) => event.preventDefault();

// A toggle while it says whether its format is on, or else a button. One that is unavailable, such as undo with nothing
// to undo, stays focusable, as a toolbar's items do.
export function ToolButton({
    label,
    keys,
    pressed,
    unavailable,
    onClick,
    children,
}: {
    label: string;
    // Its shortcut, in UI SDK's syntax.
    keys?: string;
    pressed?: boolean;
    unavailable?: boolean;
    onClick: () => void;
    children: ReactNode;
}) {
    const props = {
        disabled: unavailable,
        className: toolClassName,
        onMouseDown: keepSelection,
    };
    if (pressed !== undefined) {
        return (
            <NameTip
                name={label}
                keys={keys}
                render={<Toggle {...props} pressed={pressed} onPressedChange={onClick} />}
            >
                {children}
            </NameTip>
        );
    }
    return (
        <NameTip name={label} keys={keys} render={<ToolbarButton {...props} onClick={onClick} />}>
            {children}
        </NameTip>
    );
}
