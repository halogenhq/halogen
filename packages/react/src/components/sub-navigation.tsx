import {
    watchScrollEdges,
    type NavigationBadge,
    type SubNavigationItem,
    type SubNavigationPosition,
} from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { Icon } from '@/components/icon';
import { PanelLink } from '@/components/panel-link';
import { NavBadge } from '@/components/shell/nav-main';
import { RenderHook } from '@/components/render-hook';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { useKeptList } from '@/hooks/use-kept-list';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { useSelectedTabInView } from '@/hooks/use-selected-tab-in-view';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

type Props = {
    items?: SubNavigationItem[] | null;
    children: ReactNode;
};

// UI SDK's route tabs: each item is a link, the open page selects its own, and the visit that a link starts updates the
// selection, so the tabs have no change handler. Manual activation keeps the arrow keys from starting a visit on each
// press; Enter follows the focused link. At the start or the end, from `lg` up, the items are a column beside the page.
export function SubNavigation({ items, children }: Props) {
    const t = useTranslator();
    const position: SubNavigationPosition = usePanel().subNavigationPosition ?? 'start';
    const badges = usePage().props.subNavigationBadges as Record<string, NavigationBadge> | undefined;
    const keptList = useKeptList();
    const narrow = useIsBelow('lg');
    const edges = useRef<HTMLDivElement>(null);
    const [row, setRow] = useState<HTMLDivElement | null>(null);
    useEffect(() => watchScrollEdges(edges.current, row), [row]);
    const active = items?.find((item) => item.isActive)?.url ?? null;
    useSelectedTabInView(row, active);
    if (!items?.length) return children;
    const column = position !== 'top' && !narrow;
    const label = t('layout.sub_navigation');
    return (
        <div
            data-halogen-sub-navigation={position}
            className={cn(
                'flex min-w-0 gap-3 sm:gap-5',
                column ? 'items-start' : 'flex-col',
                column && position === 'end' && 'flex-row-reverse',
            )}
        >
            <nav aria-label={label} className={cn('min-w-0', column && 'w-56 shrink-0')}>
                <RenderHook hook="subNavigationBefore" />
                {/* The page stays outside the tabs' root, whose orientation the registry's tab lists in it would take. */}
                <Tabs
                    value={active}
                    activation="manual"
                    orientation={column ? 'vertical' : 'horizontal'}
                    className="flex-col"
                >
                    <div ref={edges} className={cn('relative', !column && ['-m-1', FADE.start, FADE.end])}>
                        <div ref={setRow} className={cn(!column && 'overflow-x-auto p-1')}>
                            <TabsList
                                variant="line"
                                aria-label={label}
                                className={cn(
                                    column
                                        ? 'w-full'
                                        : 'w-max min-w-full justify-start gap-6 p-0 shadow-[inset_0_-1px_var(--border)] group-data-horizontal/tabs:h-11 max-sm:gap-4',
                                )}
                            >
                                {items.map((item) => (
                                    <TabsTrigger
                                        key={item.url}
                                        value={item.url}
                                        aria-current={item.isActive ? 'page' : undefined}
                                        render={<PanelLink href={keptList(item.url)} />}
                                        className={cn(
                                            'flex-none group-data-horizontal/tabs:-mx-px group-data-horizontal/tabs:h-full group-data-horizontal/tabs:px-0 group-data-horizontal/tabs:after:bottom-0 group-data-vertical/tabs:min-h-8',
                                            // The labels keep the page's edge, and their targets meet between them.
                                            !column &&
                                                'before:absolute before:-inset-x-2 before:inset-y-0 sm:before:-inset-x-3',
                                        )}
                                    >
                                        {/* A phone's row has room for the labels of a record's pages alone. */}
                                        {item.icon && (
                                            <Icon
                                                name={item.icon}
                                                aria-hidden="true"
                                                className={item.label ? 'max-sm:hidden' : undefined}
                                            />
                                        )}
                                        {item.label}
                                        {badges?.[item.url] && <NavBadge badge={badges[item.url]} />}
                                    </TabsTrigger>
                                ))}
                            </TabsList>
                        </div>
                    </div>
                </Tabs>
                <RenderHook hook="subNavigationAfter" />
            </nav>
            <div className="min-w-0 flex-1">{children}</div>
        </div>
    );
}

// The fade over each edge of the row where items scroll out of view, as `watchScrollEdges` marks it.
const FADE = {
    start: 'before:pointer-events-none before:absolute before:inset-y-0 before:start-0 before:z-1 before:w-6 before:bg-linear-to-r before:from-background before:opacity-0 before:transition-opacity before:duration-100 rtl:before:bg-linear-to-l data-[scrolled-start]:before:opacity-100',
    end: 'after:pointer-events-none after:absolute after:inset-y-0 after:end-0 after:z-1 after:w-6 after:bg-linear-to-l after:from-background after:opacity-0 after:transition-opacity after:duration-100 rtl:after:bg-linear-to-r data-[scrolled-end]:after:opacity-100',
};
