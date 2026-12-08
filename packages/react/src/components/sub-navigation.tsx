import type { SubNavigationItem, SubNavigationPosition } from '@halogenhq/core';
import { Link, usePage } from '@inertiajs/react';
import { cn } from 'cn';
import type { ReactNode } from 'react';
import { Icon } from '@/components/icon';
import { RenderHook } from '@/components/render-hook';
import { useTranslator } from '@/lib/i18n';

type Props = {
    /** The record's or the cluster's pages that the user may open, as the server lists them, or none elsewhere. */
    items?: SubNavigationItem[] | null;
    /** The page's own content. */
    children: ReactNode;
};

/**
 * The sub-navigation of a record's pages, or of a cluster's resources and pages, beside the content of each of them, at
 * the panel's `subNavigationPosition`, as Filament's positions draw it. At the start, its default, or at the end, it is
 * a column of links beside the content on wide screens; above the content, `top`, it is a row of links. On narrow
 * screens it is always a row above the content, which scrolls sideways. The open page's link is the current page for
 * assistive technology. A page without items shows its content alone.
 */
export function SubNavigation({ items, children }: Props) {
    const t = useTranslator();
    const position: SubNavigationPosition = usePage().props.panel.subNavigationPosition ?? 'start';
    if (!items?.length) return children;
    const column = position !== 'top';
    return (
        <div
            data-halogen-sub-navigation={position}
            className={cn(
                'flex min-w-0 flex-col gap-6',
                column && 'lg:flex-row lg:items-start',
                position === 'end' && 'lg:flex-row-reverse',
            )}
        >
            <nav aria-label={t('layout.sub_navigation')} className={cn('min-w-0', column && 'lg:w-56 lg:shrink-0')}>
                <RenderHook hook="subNavigationBefore" />
                <ul className={cn('flex gap-1 overflow-x-auto', column && 'lg:flex-col lg:overflow-visible')}>
                    {items.map((item) => (
                        <li key={item.url} className="shrink-0">
                            <Link
                                href={item.url}
                                aria-current={item.isActive ? 'page' : undefined}
                                className={cn(
                                    'flex items-center gap-2 rounded-md px-3 py-2 text-sm font-medium whitespace-nowrap text-muted-foreground outline-none hover:bg-accent hover:text-accent-foreground focus-visible:ring-2 focus-visible:ring-ring',
                                    item.isActive && 'bg-accent text-accent-foreground',
                                )}
                            >
                                {item.icon && <Icon name={item.icon} aria-hidden="true" className="size-4 shrink-0" />}
                                {item.label}
                            </Link>
                        </li>
                    ))}
                </ul>
                <RenderHook hook="subNavigationAfter" />
            </nav>
            <div className="min-w-0 flex-1">{children}</div>
        </div>
    );
}
