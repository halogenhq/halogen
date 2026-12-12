import { EllipsisIcon } from 'lucide-react';
import { Fragment, useLayoutEffect, useRef, useState, type ReactNode, type Ref } from 'react';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

/** A control of a toolbar, and its entry in the "More" menu when the row has no room for it. */
export interface ToolbarItem {
    key: string;
    /** The control in the row. */
    control: ReactNode;
    /** Its entry in the "More" menu, a menu item that does what the control does. */
    menuItem: ReactNode;
}

/** How many of `widths` fit in `available` with `gap` between them, keeping `reserve` for the "More" button. */
export function fittingCount(widths: number[], available: number, gap: number, reserve: number): number {
    const total = widths.reduce((sum, width) => sum + width, 0) + gap * Math.max(0, widths.length - 1);
    if (total <= available) return widths.length;
    let used = reserve;
    let count = 0;
    for (const width of widths) {
        if (used + gap + width > available) break;
        used += gap + width;
        count++;
    }
    return count;
}

type Props = {
    items: ToolbarItem[];
    /** The control that ends the row after the "More" button, such as a page's primary action, which never leaves it. */
    primary?: ReactNode;
    /** Entries that the "More" menu always ends with, apart from the rest, such as a page's destructive actions. */
    menuEnd?: ReactNode;
    /** The accessible name of the row. */
    label?: string;
    /** The "More" button, which an action run from the menu returns the focus to. */
    moreRef?: Ref<HTMLButtonElement>;
    className?: string;
};

/**
 * A row of controls that keeps the first ones and moves the rest into a "More" menu as the row narrows (priority-plus):
 * a `ResizeObserver` measures the row and its controls, never a count, so the row fits whatever room the header, the
 * table or the modal gives it. The controls come in priority order, and the menu lists the rest in the same order,
 * then `menuEnd` apart. A control out of the row stays in it, hidden and inert, so that it is measured again when room
 * comes back. The `primary` control and the "More" button keep their room first.
 */
export function Toolbar({ items, primary, menuEnd, label, moreRef, className }: Props) {
    const t = useTranslator();
    const row = useRef<HTMLDivElement>(null);
    const [shown, setShown] = useState(items.length);
    const alwaysMore = !!menuEnd;
    const hasPrimary = !!primary;

    useLayoutEffect(() => {
        const element = row.current;
        if (!element) return;
        const measure = () => {
            const width = (selector: string) =>
                element.querySelector<HTMLElement>(`:scope > ${selector}`)?.getBoundingClientRect().width ?? 0;
            const controls = [...element.querySelectorAll<HTMLElement>(':scope > [data-toolbar-item]')];
            const gap = Number.parseFloat(getComputedStyle(element).columnGap) || 0;
            const widths = controls.map((control) => control.getBoundingClientRect().width);
            const more = width('[data-toolbar-more]');
            const fixed = (hasPrimary ? width('[data-toolbar-primary]') + gap : 0) + (alwaysMore ? more + gap : 0);
            setShown(fittingCount(widths, element.clientWidth - fixed, gap, alwaysMore ? 0 : more));
        };
        const observer = new ResizeObserver(measure);
        observer.observe(element);
        for (const child of element.children) observer.observe(child);
        measure();
        return () => observer.disconnect();
    }, [items, hasPrimary, alwaysMore]);

    const overflow = items.slice(shown);
    const hasMenu = overflow.length > 0 || alwaysMore;
    return (
        <div ref={row} role="group" aria-label={label} className={cn('overflow-toolbar', className)}>
            {items.map((item, index) => (
                <div
                    key={item.key}
                    data-toolbar-item=""
                    data-overflow={index >= shown ? '' : undefined}
                    inert={index >= shown}
                    className="flex shrink-0"
                >
                    {item.control}
                </div>
            ))}
            <div data-toolbar-more="" data-overflow={hasMenu ? undefined : ''} inert={!hasMenu}>
                <DropdownMenu>
                    <DropdownMenuTrigger
                        ref={moreRef}
                        render={<Button variant="outline" size="icon" className="relative hit-area" />}
                        aria-label={t('actions.more')}
                    >
                        <EllipsisIcon aria-hidden="true" />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align="end" className="w-max!">
                        {overflow.map((item) => (
                            <Fragment key={item.key}>{item.menuItem}</Fragment>
                        ))}
                        {menuEnd && overflow.length > 0 && <DropdownMenuSeparator />}
                        {menuEnd}
                    </DropdownMenuContent>
                </DropdownMenu>
            </div>
            {primary && <div data-toolbar-primary="">{primary}</div>}
        </div>
    );
}
