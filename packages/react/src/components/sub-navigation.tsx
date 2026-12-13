import type { NavigationBadge, SubNavigationItem, SubNavigationPosition } from '@halogenhq/core';
import { Link, usePage } from '@inertiajs/react';
import { useRef, useState, type ReactNode } from 'react';
import { Icon } from '@/components/icon';
import { NavBadge } from '@/components/nav-main';
import { RenderHook } from '@/components/render-hook';
import { useScrollEdges } from '@/hooks/use-table-scrolling';
import { cn } from '@/lib/cn';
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
 * screens it is always a row above the content, which scrolls sideways and fades at an edge where links scroll out of
 * view. Its links are navigation items' height, which a coarse pointer grows to 44 px, and the open page's link is the
 * current page for assistive technology. A cluster's links carry the badges of its members, and a record's those of the
 * resources nested under it, which the page loads after it shows. A page without items shows its content alone.
 */
export function SubNavigation({ items, children }: Props) {
    const t = useTranslator();
    const { props } = usePage();
    const position: SubNavigationPosition = props.panel.subNavigationPosition ?? 'start';
    const badges = props.subNavigationBadges as Record<string, NavigationBadge> | undefined;
    const edges = useRef<HTMLDivElement>(null);
    const [row, setRow] = useState<HTMLDivElement | null>(null);
    useScrollEdges(edges, row);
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
                <div
                    ref={edges}
                    className={cn('relative', FADE.start, FADE.end, column && 'lg:before:hidden lg:after:hidden')}
                >
                    <div ref={setRow} className={cn('-m-1 overflow-x-auto p-1', column && 'lg:overflow-visible')}>
                        <ul className={cn('flex gap-1', column && 'lg:flex-col')}>
                            {items.map((item) => (
                                <li key={item.url} className="shrink-0">
                                    <Link
                                        href={item.url}
                                        aria-current={item.isActive ? 'page' : undefined}
                                        className={cn(
                                            'flex min-h-nav-item items-center gap-2 rounded-md px-3 py-2 text-sm font-medium whitespace-nowrap text-muted-foreground outline-none hover:bg-accent hover:text-accent-foreground focus-visible:ring-3 focus-visible:ring-ring/50',
                                            item.isActive && 'bg-accent text-accent-foreground',
                                        )}
                                    >
                                        {item.icon && (
                                            <Icon name={item.icon} aria-hidden="true" className="size-4 shrink-0" />
                                        )}
                                        <span className="flex-1">{item.label}</span>
                                        {badges?.[item.url] && <NavBadge badge={badges[item.url]} />}
                                    </Link>
                                </li>
                            ))}
                        </ul>
                    </div>
                </div>
                <RenderHook hook="subNavigationAfter" />
            </nav>
            <div className="min-w-0 flex-1">{children}</div>
        </div>
    );
}

/** The fade over each edge of the row where links scroll out of view, as `useScrollEdges` marks it. */
const FADE = {
    start: 'before:pointer-events-none before:absolute before:inset-y-0 before:start-0 before:z-raised before:w-6 before:bg-linear-to-r before:from-background before:opacity-0 before:transition-opacity before:duration-(--duration-fast) rtl:before:bg-linear-to-l data-[scrolled-start]:before:opacity-100',
    end: 'after:pointer-events-none after:absolute after:inset-y-0 after:end-0 after:z-raised after:w-6 after:bg-linear-to-l after:from-background after:opacity-0 after:transition-opacity after:duration-(--duration-fast) rtl:after:bg-linear-to-r data-[scrolled-end]:after:opacity-100',
};
