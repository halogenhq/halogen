import { EllipsisIcon } from 'lucide-react';
import { Fragment, useLayoutEffect, useRef, useState, type ReactNode, type Ref } from 'react';
import { Button } from '@/components/patterns/button';
import { fitActions } from '@/components/patterns/page-header';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

export interface ToolbarItem {
    key: string;
    control: ReactNode;
    // The "More" menu's item that does what the control does, once the row has no room for the control.
    menuItem: ReactNode;
}

// `reserve` keeps room for the "More" button once some control doesn't fit. `available` is a whole number of pixels,
// which a row as wide as its controls can round below them.
export function fittingCount(widths: number[], available: number, gap: number, reserve: number): number {
    const total = widths.reduce((sum, width) => sum + width, 0) + gap * Math.max(0, widths.length - 1);
    if (total < available + 1) return widths.length;
    // A permanent menu has already taken its gap out of the available width.
    let used = reserve || -gap;
    let count = 0;
    for (const width of widths) {
        if (used + gap + width > available) break;
        used += gap + width;
        count++;
    }
    return count;
}

// What the row takes of `room`, which a page's header leaves it beside a long title.
export function takenWidth(widths: number[], room: number, gap: number, more: number, isAlwaysMore: boolean): number {
    const menu = more + gap;
    const count = fittingCount(widths, room - (isAlwaysMore ? menu : 0), gap, isAlwaysMore ? 0 : more);
    const taken = widths.slice(0, count).reduce((sum, width) => sum + width + gap, 0);
    return Math.max(0, taken + (isAlwaysMore || count < widths.length ? menu : 0) - gap);
}

type Props = {
    items: ToolbarItem[];
    // Ends the row after the "More" button and never leaves it, as a page's primary action.
    primary?: ReactNode;
    // The "More" menu always ends with these, apart from the rest, as a page's destructive actions.
    menuEnd?: ReactNode;
    label?: string;
    // An action run from the menu returns the focus here.
    moreRef?: Ref<HTMLButtonElement>;
    // The "More" button's: a small ghost one where the row's controls are, as in the selection bar, and a page's own.
    size?: 'sm' | 'default' | 'lg';
    // Keeps every item in the "More" menu, whatever the row's room.
    isFolded?: boolean;
    className?: string;
};

// A control out of the row stays in it, hidden and inert, so that it is measured again when room comes back.
export function Toolbar({
    items,
    primary,
    menuEnd,
    label,
    moreRef,
    size = 'default',
    isFolded = false,
    className,
}: Props) {
    const t = useTranslator();
    const row = useRef<HTMLDivElement>(null);
    const [fitting, setFitting] = useState(items.length);
    const shown = isFolded ? 0 : fitting;
    const alwaysMore = !!menuEnd;
    const hasPrimary = !!primary;
    // Callers build the items as they render. Another set of controls is measured at once, and the observer sees a
    // control that changes its width.
    const keys = items.map((item) => item.key).join('\n');

    useLayoutEffect(() => {
        const element = row.current;
        if (!element) return;
        const cell = element.parentElement?.matches('[data-slot="page-actions"]') ? element.parentElement : null;
        const measure = () => {
            const width = (selector: string) =>
                element.querySelector<HTMLElement>(`:scope > ${selector}`)?.getBoundingClientRect().width ?? 0;
            const controls = [...element.querySelectorAll<HTMLElement>(':scope > [data-toolbar-item]')];
            const gap = Number.parseFloat(getComputedStyle(element).columnGap) || 0;
            const widths = controls.map((control) => control.getBoundingClientRect().width);
            const more = width('[data-toolbar-more]');
            const main = hasPrimary ? width('[data-toolbar-primary]') + gap : 0;
            const fixed = main + (alwaysMore ? more + gap : 0);
            setFitting(fittingCount(widths, element.clientWidth - fixed, gap, alwaysMore ? 0 : more));
            if (cell)
                fitActions(cell, element, (room) => takenWidth(widths, room - main, gap, more, alwaysMore) + main);
        };
        const observer = new ResizeObserver(measure);
        observer.observe(element);
        for (const child of element.children) observer.observe(child);
        if (cell) observer.observe(cell.parentElement!);
        measure();
        return () => observer.disconnect();
    }, [keys, hasPrimary, alwaysMore]);

    const overflow = items.slice(shown);
    const hasMenu = overflow.length > 0 || alwaysMore;
    return (
        <div
            ref={row}
            role="group"
            aria-label={label}
            className={cn('relative flex min-w-0 items-center gap-2', className)}
        >
            {items.map((item, index) => (
                <div
                    key={item.key}
                    data-toolbar-item=""
                    data-overflow={index >= shown ? '' : undefined}
                    inert={index >= shown}
                    className="flex shrink-0 data-overflow:pointer-events-none data-overflow:invisible data-overflow:absolute"
                >
                    {item.control}
                </div>
            ))}
            <div
                data-toolbar-more=""
                data-overflow={hasMenu ? undefined : ''}
                inert={!hasMenu}
                className="data-overflow:pointer-events-none data-overflow:invisible data-overflow:absolute"
            >
                <DropdownMenu>
                    <DropdownMenuTrigger
                        ref={moreRef}
                        render={
                            <Button
                                variant={size === 'sm' ? 'ghost' : 'outline'}
                                size={size === 'default' ? 'icon' : `icon-${size}`}
                            />
                        }
                        aria-label={t('actions.more')}
                    >
                        <EllipsisIcon aria-hidden="true" />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align="end" className="w-max!">
                        {overflow.length > 0 && (
                            <DropdownMenuGroup>
                                {overflow.map((item) => (
                                    <Fragment key={item.key}>{item.menuItem}</Fragment>
                                ))}
                            </DropdownMenuGroup>
                        )}
                        {menuEnd && overflow.length > 0 && <DropdownMenuSeparator />}
                        {menuEnd}
                    </DropdownMenuContent>
                </DropdownMenu>
            </div>
            {primary && (
                <div data-toolbar-primary="" className="flex flex-none">
                    {primary}
                </div>
            )}
        </div>
    );
}
