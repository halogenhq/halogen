import type { BreadcrumbItem as Crumb } from '@halogenhq/core';
import { Link, usePage } from '@inertiajs/react';
import { ArrowLeftIcon } from 'lucide-react';
import { Fragment } from 'react';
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

/**
 * The bar above a page, which sticks to the top of the window as the page scrolls: the sidebar's toggle, the page's
 * breadcrumbs and the bell. The last crumb is the current page, and the crumbs truncate rather than wrap. A lone crumb
 * that only repeats the page's heading is left out, as are all of them in a panel without breadcrumbs. Below `sm`, a
 * link back to the first crumb that links somewhere, such as "Back to Posts", stands for them.
 */
export function AppSidebarHeader({ title, breadcrumbs }: { title: string; breadcrumbs: Crumb[] }) {
    const { panel } = usePage().props;
    const t = useTranslator();
    const { isMobile } = useSidebar();
    const crumbs =
        panel.withoutBreadcrumbs || (breadcrumbs.length === 1 && breadcrumbs[0].title === title) ? [] : breadcrumbs;
    const back = crumbs.find((crumb) => crumb.href);

    return (
        // It inherits the inset's rounded corners, which its background would otherwise cover.
        <header className="sticky top-0 z-10 flex h-14 shrink-0 items-center gap-2 rounded-t-[inherit] border-b bg-background px-4">
            {/* A sidebar that never collapses has its toggle only where it opens over the page. */}
            {(isMobile || panel.sidebar?.collapsible !== 'none') && (
                <>
                    <SidebarTrigger className="-ms-1" />
                    <Separator orientation="vertical" className="me-2 data-vertical:h-4 data-vertical:self-center" />
                </>
            )}
            {crumbs.length > 0 && (
                <Breadcrumb className="hidden min-w-0 sm:block">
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
            <div className="ms-auto flex shrink-0 items-center gap-2">
                <DatabaseNotificationsTrigger placement="topbar" />
                <NavUser placement="topbar" />
            </div>
        </header>
    );
}
