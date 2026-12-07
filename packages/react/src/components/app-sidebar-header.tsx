import type { BreadcrumbItem as Crumb, NavigationPlace } from '@halogenhq/core';
import { Link, usePage } from '@inertiajs/react';
import { ArrowLeftIcon } from 'lucide-react';
import { Fragment, lazy, Suspense } from 'react';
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
import { Separator } from '@/components/ui/separator';
import { SidebarTrigger, useSidebar } from '@/components/ui/sidebar';
import { useTranslator } from '@/lib/i18n';

// Only a panel with its navigation in the topbar draws it, and only from the sidebar's breakpoint up.
const TopNavigation = lazy(() =>
    import('@/components/top-navigation').then((module) => ({ default: module.TopNavigation })),
);

/**
 * The bar above a page, which sticks to the top of the window as the page scrolls. With the navigation in the
 * sidebar, it holds the sidebar's toggle, the page's breadcrumbs and the bell. With the navigation in the topbar, it
 * holds the brand and the navigation in their place, and below the sidebar's breakpoint the toggle of the sidebar that
 * opens over the page; without navigation, the brand and the breadcrumbs. The user menu ends it when the panel places
 * it here.
 */
export function AppSidebarHeader({
    title,
    breadcrumbs,
    place,
}: {
    title: string;
    breadcrumbs: Crumb[];
    place: NavigationPlace;
}) {
    const { panel } = usePage().props;
    const t = useTranslator();
    const { isMobile, open, openMobile } = useSidebar();
    // A sidebar that never collapses has its toggle only where it opens over the page.
    const toggle =
        place === 'sidebar' ? isMobile || panel.sidebar?.collapsible !== 'none' : place === 'topbar' && isMobile;

    return (
        // It inherits the inset's rounded corners, which its background would otherwise cover.
        <header className="sticky top-0 z-10 flex h-14 shrink-0 items-center gap-2 rounded-t-[inherit] border-b bg-background px-4">
            {toggle && (
                <>
                    <SidebarTrigger
                        className="-ms-1"
                        aria-label={t('layout.sidebar.toggle')}
                        aria-expanded={isMobile ? openMobile : open}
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
                <DatabaseNotificationsTrigger placement="topbar" />
                <NavUser placement="topbar" />
            </div>
        </header>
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
