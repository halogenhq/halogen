import { cn } from 'cn';
import { EllipsisIcon } from 'lucide-react';
import { Fragment, useLayoutEffect, useRef, useState, type ReactNode } from 'react';
import { Button } from '@/components/ui/button';
import { DropdownMenu, DropdownMenuContent, DropdownMenuTrigger } from '@/components/ui/dropdown-menu';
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

/**
 * A row of controls that keeps the first ones and moves the rest into a "More" menu as the row narrows (priority-plus):
 * a `ResizeObserver` measures the row and its controls, never a count, so the row fits whatever room the header, the
 * table or the modal gives it. The controls come in priority order, the primary first, and the menu lists the rest in
 * the same order. A control out of the row stays in it, hidden and inert, so that it is measured again when room comes
 * back.
 */
export function Toolbar({ items, label, className }: { items: ToolbarItem[]; label?: string; className?: string }) {
    const t = useTranslator();
    const row = useRef<HTMLDivElement>(null);
    const [shown, setShown] = useState(items.length);

    useLayoutEffect(() => {
        const element = row.current;
        if (!element) return;
        const measure = () => {
            const controls = [...element.querySelectorAll<HTMLElement>(':scope > [data-toolbar-item]')];
            const more = element.querySelector<HTMLElement>(':scope > [data-toolbar-more]');
            const gap = Number.parseFloat(getComputedStyle(element).columnGap) || 0;
            const widths = controls.map((control) => control.getBoundingClientRect().width);
            const reserve = more?.getBoundingClientRect().width ?? 0;
            setShown(fittingCount(widths, element.clientWidth, gap, reserve));
        };
        const observer = new ResizeObserver(measure);
        observer.observe(element);
        for (const child of element.children) observer.observe(child);
        measure();
        return () => observer.disconnect();
    }, [items]);

    const overflow = items.slice(shown);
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
            <div data-toolbar-more="" data-overflow={overflow.length ? undefined : ''} inert={!overflow.length}>
                <DropdownMenu>
                    <DropdownMenuTrigger
                        render={<Button variant="outline" size="icon" className="relative hit-area" />}
                        aria-label={t('actions.more')}
                    >
                        <EllipsisIcon aria-hidden="true" />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align="end">
                        {overflow.map((item) => (
                            <Fragment key={item.key}>{item.menuItem}</Fragment>
                        ))}
                    </DropdownMenuContent>
                </DropdownMenu>
            </div>
        </div>
    );
}
