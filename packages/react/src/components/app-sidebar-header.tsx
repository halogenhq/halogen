import type { BreadcrumbItem as Crumb, NavigationPlace } from '@halogenhq/core';
import { Link, usePage } from '@inertiajs/react';
import { useShortcutHint } from '@ui-sdk/react/shortcuts';
import { ArrowLeftIcon, SearchIcon } from 'lucide-react';
import { Fragment, lazy, Suspense } from 'react';
import { SIDEBAR_ID } from '@/components/app-sidebar';
import { BrandLogo, BrandMonogram } from '@/components/brand-logo';
import { DatabaseNotificationsTrigger } from '@/components/database-notifications-trigger';
import { NavUser } from '@/components/nav-user';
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
import { SidebarTrigger, useSidebar } from '@/components/ui/sidebar';
import { useTranslator } from '@/lib/i18n';

// Only a panel with its navigation in the topbar draws it, and only from the sidebar's breakpoint up.
const TopNavigation = lazy(() =>
    import('@/components/top-navigation').then((module) => ({ default: module.TopNavigation })),
);

/**
 * The bar above a page, as high as the `--topbar-height` token, which sticks to the top of the window as the page
 * scrolls (U9). With the navigation in the sidebar, it holds the sidebar's toggle and the page's breadcrumbs; with the
 * navigation in the topbar, the brand and the navigation in their place, and below the sidebar's breakpoint the toggle
 * of the sidebar that opens over the page; without navigation, the brand and the breadcrumbs. Its end holds the search
 * field, which opens the command palette as ⌘K does, then the bell and the user menu as the user's avatar, unless the
 * panel places those at the sidebar's foot.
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
    const t = useTranslator();
    const { isMobile, open, openMobile } = useSidebar();
    // A sidebar that never collapses has its toggle only where it opens over the page.
    const toggle =
        place === 'sidebar' ? isMobile || panel.sidebar?.collapsible !== 'none' : place === 'topbar' && isMobile;

    return (
        <header className="sticky top-0 z-shell flex h-topbar shrink-0 items-center gap-2 border-b bg-background px-page">
            {toggle && (
                <>
                    <SidebarTrigger
                        aria-label={t('layout.sidebar.toggle')}
                        aria-expanded={isMobile ? openMobile : open}
                        aria-controls={isMobile ? undefined : SIDEBAR_ID}
                    />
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
            {place === 'topbar' ? (
                !isMobile && (
                    <Suspense>
                        <TopNavigation />
                    </Suspense>
                )
            ) : (
                <PageBreadcrumbs title={title} breadcrumbs={breadcrumbs} />
            )}
            <div className="ms-auto flex shrink-0 items-center gap-2">
                <SearchField onOpen={onSearch} />
                <DatabaseNotificationsTrigger placement="topbar" />
                <NavUser placement="topbar" />
            </div>
        </header>
    );
}

/**
 * The top bar's search field, a button that looks like one and opens the command palette, with the hint of its
 * shortcut, ⌘K on Apple's devices and Ctrl+K elsewhere. Below `md` it keeps its icon alone, named by its label.
 */
function SearchField({ onOpen }: { onOpen: () => void }) {
    const t = useTranslator();
    const hint = useShortcutHint('mod+k');
    return (
        <Button
            variant="outline"
            aria-haspopup="dialog"
            aria-keyshortcuts={hint.ariaKeyshortcuts}
            onClick={onOpen}
            className="bg-card text-muted-foreground max-md:size-8 max-md:px-0 md:w-56 md:justify-start"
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
                <Breadcrumb aria-label={t('layout.breadcrumbs')} className="hidden min-w-0 sm:block">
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
