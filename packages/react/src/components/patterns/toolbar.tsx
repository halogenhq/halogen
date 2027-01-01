import { fitActions, fittingCount, primaryWidth, takenWidth } from '@halogenhq/core/fit';
import { EllipsisIcon } from 'lucide-react';
import { Fragment, useLayoutEffect, useRef, useState, type ReactNode, type Ref } from 'react';
import { Button } from '@/components/patterns/button';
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

type Props = {
    items: ToolbarItem[];
    // Stands before the "More" button and never leaves the row, as a page's own Discussion button.
    controls?: ReactNode;
    // Ends the row after the "More" button and never leaves it, as a page's primary action.
    primary?: ReactNode;
    // The "More" menu always ends with these, apart from the rest, as a page's destructive actions.
    menuEnd?: ReactNode;
    label?: string;
    // An action run from the menu returns the focus here.
    moreRef?: Ref<HTMLButtonElement>;
    // The "More" button's: a small ghost one where the row's controls are, as in the selection bar, and a page's own.
    size?: 'sm' | 'default' | 'lg';
    // Keeps several items in the "More" menu, whatever the row's room. A lone one stands by itself while it fits.
    isFolded?: boolean;
    className?: string;
};

// A control out of the row stays in it, hidden and inert, so that it is measured again when room comes back.
export function Toolbar({
    items,
    controls,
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
    const alwaysMore = !!menuEnd;
    const shown = isFolded && (items.length > 1 || alwaysMore) ? 0 : fitting;
    const hasPrimary = !!primary;
    const hasControls = !!controls;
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
            const gap = Number.parseFloat(getComputedStyle(element).columnGap) || 0;
            const widths = [...element.querySelectorAll<HTMLElement>(':scope > [data-toolbar-item]')].map(
                (item) => item.getBoundingClientRect().width,
            );
            const more = width('[data-toolbar-more]');
            const kept =
                (hasControls ? width('[data-toolbar-controls]') + gap : 0) +
                (hasPrimary ? primaryWidth(element) + gap : 0);
            const fixed = kept + (alwaysMore ? more + gap : 0);
            setFitting(fittingCount(widths, element.clientWidth - fixed, gap, alwaysMore ? 0 : more));
            if (cell)
                fitActions(cell, element, (room) => takenWidth(widths, room - kept, gap, more, alwaysMore) + kept);
        };
        const observer = new ResizeObserver(measure);
        observer.observe(element);
        for (const child of element.children) observer.observe(child);
        if (cell) observer.observe(cell.parentElement!);
        measure();
        return () => observer.disconnect();
    }, [keys, hasControls, hasPrimary, alwaysMore]);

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
            {controls && (
                <div data-toolbar-controls="" className="flex flex-none items-center gap-2">
                    {controls}
                </div>
            )}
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
                <div data-toolbar-primary="" className="flex max-w-(--primary-width) flex-none *:max-w-full">
                    {primary}
                </div>
            )}
        </div>
    );
}
