import { cn } from 'cn';
import { useState, type KeyboardEvent, type ReactNode } from 'react';
import { toggleVariants } from '@/components/ui/toggle';

/** What a button of the toolbar spreads onto itself to take part in its single tab stop. */
export type ToolbarButtonProps = {
    'data-tool': string;
    tabIndex: number;
    onFocus: () => void;
    className: string;
};

/**
 * An editor's toolbar: `groups` of tools, which `renderTool` renders as buttons, as one tab stop, the button last
 * focused, whose neighbours the arrow keys, Home and End reach.
 */
export function EditorToolbar<T extends string>({
    groups,
    label,
    renderTool,
}: {
    groups: T[][];
    label: string;
    renderTool: (tool: T, button: ToolbarButtonProps) => ReactNode;
}) {
    const [current, setCurrent] = useState(0);
    const stop = Math.min(current, groups.flat().length - 1);

    const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
        const buttons = Array.from(event.currentTarget.querySelectorAll<HTMLButtonElement>('button[data-tool]'));
        const from = buttons.indexOf(document.activeElement as HTMLButtonElement);
        const forward = getComputedStyle(event.currentTarget).direction === 'rtl' ? -1 : 1;
        const to = {
            ArrowRight: from + forward,
            ArrowLeft: from - forward,
            Home: 0,
            End: buttons.length - 1,
        }[event.key];
        if (to === undefined || from === -1) return;
        event.preventDefault();
        buttons[(to + buttons.length) % buttons.length]?.focus();
    };

    let index = -1;
    return (
        <div
            role="toolbar"
            aria-label={label}
            onKeyDown={onKeyDown}
            className="flex flex-wrap items-center gap-1 border-b border-input-border p-1"
        >
            {groups.map((group, groupIndex) => (
                <div key={groupIndex} className="flex items-center gap-0.5 not-first:border-s not-first:ps-1">
                    {group.map((tool) => {
                        index += 1;
                        const position = index;
                        return renderTool(tool, {
                            'data-tool': tool,
                            tabIndex: position === stop ? 0 : -1,
                            onFocus: () => setCurrent(position),
                            className: toggleVariants({ size: 'sm' }),
                        });
                    })}
                </div>
            ))}
        </div>
    );
}

/** A button of the toolbar. One that is unavailable, such as undo with nothing to undo, stays focusable. */
export function ToolButton({
    label,
    pressed,
    unavailable,
    onClick,
    children,
    ...button
}: ToolbarButtonProps & {
    label: string;
    pressed?: boolean;
    unavailable?: boolean;
    onClick: () => void;
    children: ReactNode;
}) {
    return (
        <button
            type="button"
            {...button}
            className={cn(button.className, 'aria-disabled:opacity-50')}
            aria-label={label}
            title={label}
            aria-pressed={pressed}
            aria-disabled={unavailable || undefined}
            // Keeps the editor's selection, which a click on the button would otherwise move focus away from.
            onMouseDown={(event) => event.preventDefault()}
            onClick={unavailable ? undefined : onClick}
        >
            {children}
        </button>
    );
}
