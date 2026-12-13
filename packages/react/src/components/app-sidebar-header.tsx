import type { BreadcrumbItem as Crumb, NavigationPlace, Panel } from '@halogenhq/core';
import { Link, usePage } from '@inertiajs/react';
import { useShortcutHint } from '@ui-sdk/react/shortcuts';
import { ArrowLeftIcon, SearchIcon } from 'lucide-react';
import { Fragment, lazy } from 'react';
import { Suspense } from '@/components/suspense';
import { SidebarToggle, TenantMenu, TenantMenuPlaceholder } from '@/components/app-sidebar';
import { BrandLogo, BrandMonogram } from '@/components/brand-logo';
import { DatabaseNotificationsTrigger } from '@/components/database-notifications-trigger';
import { controlSurface } from '@/components/fields/control-state';
import { NavUser } from '@/components/nav-user';
import { RenderHook } from '@/components/render-hook';
import {
    Breadcrumb,
    BreadcrumbItem,
    BreadcrumbLink,
    BreadcrumbList,
    BreadcrumbPage,
    BreadcrumbSeparator,
} from '@/components/ui/breadcrumb';
import { Button } from '@/components/ui/button';
import { Kbd } from '@/components/ui/kbd';
import { Separator } from '@/components/ui/separator';
import { useShellSidebar } from '@/hooks/use-shell-sidebar';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// Only a panel with its navigation in the topbar draws it, and only from the sidebar's breakpoint up.
const TopNavigation = lazy(() =>
    import('@/components/top-navigation').then((module) => ({ default: module.TopNavigation })),
);

/**
 * The bar above a page, as high as the `--topbar-height` token, which sticks to the top of the window as the page
 * scrolls (U9). With the navigation in the sidebar, it holds the sidebar's toggle and the page's breadcrumbs; with the
 * navigation in the topbar, the brand, the tenant menu and the navigation in their place, and below the sidebar's
 * breakpoint the toggle of the sidebar that opens over the page, which then holds the tenant menu; without navigation,
 * the brand, the tenant menu and the breadcrumbs. Its end holds the search field, which opens the command palette as
 * ⌘K does, then the bell and the user menu as the user's avatar, unless the panel places those at the sidebar's foot.
 */
export function AppSidebarHeader({
    title,
    breadcrumbs,
    place,
    onSearch,
}: {
    title: string;
    breadcrumbs: Crumb[];
    place: NavigationPlace;
    /** Opens the command palette. */
    onSearch: () => void;
}) {
    const { panel } = usePage().props;
    const { overPage } = useShellSidebar();
    // A sidebar that never collapses has its toggle only where it opens over the page.
    const toggle =
        place === 'sidebar' ? overPage || panel.sidebar?.collapsible !== 'none' : place === 'topbar' && overPage;

    return (
        <header
            data-halogen-topbar=""
            className="sticky top-0 z-shell flex h-topbar shrink-0 items-center gap-2 border-b bg-background px-page"
        >
            <RenderHook hook="topbarStart" />
            {toggle && (
                <>
                    <SidebarToggle />
                    <Separator orientation="vertical" className="me-2 data-vertical:h-4 data-vertical:self-center" />
                </>
            )}
            {place !== 'sidebar' && (
                <Link href={panel.homeUrl ?? panel.path} prefetch className="me-2 flex shrink-0 items-center gap-2">
                    {panel.brandLogo ? (
                        <BrandLogo panel={panel} className="object-contain object-left" />
                    ) : (
                        <>
                            <BrandMonogram panel={panel} />
                            <span className="truncate font-semibold">{panel.brandName}</span>
                        </>
                    )}
                </Link>
            )}
            {panel.tenant?.menu && place !== 'sidebar' && !(place === 'topbar' && overPage) && (
                <Suspense fallback={<TenantMenuPlaceholder placement="topbar" />}>
                    <TenantMenu placement="topbar" />
                </Suspense>
            )}
            {place === 'topbar' ? (
                !overPage && (
                    <Suspense>
                        <TopNavigation />
                    </Suspense>
                )
            ) : (
                <PageBreadcrumbs title={title} breadcrumbs={breadcrumbs} />
            )}
            <div className="ms-auto flex shrink-0 items-center gap-2">
                <RenderHook hook="globalSearchBefore" />
                <SearchField onOpen={onSearch} />
                <RenderHook hook="globalSearchAfter" />
                <DatabaseNotificationsTrigger placement="topbar" />
                <NavUser placement="topbar" />
                <RenderHook hook="topbarEnd" />
            </div>
        </header>
    );
}

/**
 * The top bar's search field, a button that looks like one and opens the command palette, which searches the records
 * in a panel with a global search, so that the search is in sight and reachable without the keyboard. It shows the
 * hint of the palette's first key binding (`paletteKeys`), ⌘K on Apple's devices and Ctrl+K elsewhere unless the panel
 * sets another. Below `md` it keeps its icon alone, named by its label.
 */
function SearchField({ onOpen }: { onOpen: () => void }) {
    const t = useTranslator();
    const { panel } = usePage().props;
    const hint = useShortcutHint(paletteKeys(panel).split(' ')[0]);
    return (
        <Button
            variant="outline"
            aria-haspopup="dialog"
            aria-keyshortcuts={hint.ariaKeyshortcuts}
            onClick={onOpen}
            className={cn(
                controlSurface,
                'h-control text-muted-foreground max-md:size-control max-md:px-0 md:w-56 md:justify-start',
            )}
        >
            <SearchIcon aria-hidden="true" />
            <span className="max-md:sr-only">{t('layout.search')}</span>
            <Kbd aria-hidden="true" className="ms-auto max-md:hidden">
                {hint.text}
            </Kbd>
        </Button>
    );
}

/**
 * The keys that open the command palette, each apart by a space as UI SDK takes them: the global search's key
 * bindings, or ⌘K or Ctrl+K in a panel without one.
 */
export function paletteKeys(panel: Pick<Panel, 'globalSearch'>): string {
    return panel.globalSearch?.keyBindings || 'mod+k';
}

/**
 * The page's breadcrumbs, in the topbar or at the head of the content. The last crumb is the current page, and the
 * crumbs truncate rather than wrap. A lone crumb that only repeats the page's heading is left out, as are all of them in
 * a panel without breadcrumbs. Below `sm`, a link back to the first crumb that links somewhere, such as "Back to
 * Posts", stands for them.
 */
export function PageBreadcrumbs({ title, breadcrumbs }: { title: string; breadcrumbs: Crumb[] }) {
    const { panel } = usePage().props;
    const t = useTranslator();
    const crumbs =
        panel.withoutBreadcrumbs || (breadcrumbs.length === 1 && breadcrumbs[0].title === title) ? [] : breadcrumbs;
    const back = crumbs.find((crumb) => crumb.href);

    return (
        <>
            {crumbs.length > 0 && (
                <Breadcrumb
                    data-halogen-breadcrumbs=""
                    aria-label={t('layout.breadcrumbs')}
                    className="hidden min-w-0 sm:block"
                >
                    <BreadcrumbList className="flex-nowrap">
                        {crumbs.map((crumb, index) => (
                            <Fragment key={index}>
                                {index > 0 && <BreadcrumbSeparator />}
                                <BreadcrumbItem className="min-w-0">
                                    {index === crumbs.length - 1 ? (
                                        <BreadcrumbPage className="truncate">{crumb.title}</BreadcrumbPage>
                                    ) : crumb.href ? (
                                        <BreadcrumbLink className="truncate" render={<Link href={crumb.href} />}>
                                            {crumb.title}
                                        </BreadcrumbLink>
                                    ) : (
                                        <span className="truncate">{crumb.title}</span>
                                    )}
                                </BreadcrumbItem>
                            </Fragment>
                        ))}
                    </BreadcrumbList>
                </Breadcrumb>
            )}
            {back?.href && (
                <Button variant="ghost" size="sm" className="min-w-0 sm:hidden" render={<Link href={back.href} />}>
                    <ArrowLeftIcon className="rtl:rotate-180" />
                    <span className="truncate">{t('layout.back', { title: back.title })}</span>
                </Button>
            )}
        </>
    );
}
