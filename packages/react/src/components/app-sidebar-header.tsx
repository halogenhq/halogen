import { Link, usePage } from '@inertiajs/react';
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
import { Separator } from '@/components/ui/separator';
import { SidebarTrigger } from '@/components/ui/sidebar';
import type { BreadcrumbItem as Crumb } from '@/types';

/**
 * The bar above a page: the sidebar's toggle, the page's breadcrumbs and the bell. The last crumb is the current page.
 * A lone crumb that only repeats the page's heading is left out, as are all of them in a panel without breadcrumbs.
 */
export function AppSidebarHeader({ title, breadcrumbs }: { title: string; breadcrumbs: Crumb[] }) {
    const { panel } = usePage().props;
    const crumbs =
        panel.withoutBreadcrumbs || (breadcrumbs.length === 1 && breadcrumbs[0].title === title) ? [] : breadcrumbs;

    return (
        <header className="flex h-14 shrink-0 items-center gap-2 border-b px-4">
            {/* A sidebar that never collapses has its toggle only where it opens over the page. */}
            <SidebarTrigger className={panel.sidebar?.collapsible === 'none' ? '-ml-1 md:hidden' : '-ml-1'} />
            <Separator orientation="vertical" className="mr-2 data-vertical:h-4" />
            {crumbs.length > 0 && (
                <Breadcrumb>
                    <BreadcrumbList>
                        {crumbs.map((crumb, index) => (
                            <Fragment key={index}>
                                {index > 0 && <BreadcrumbSeparator />}
                                <BreadcrumbItem>
                                    {index === crumbs.length - 1 ? (
                                        <BreadcrumbPage>{crumb.title}</BreadcrumbPage>
                                    ) : crumb.href ? (
                                        <BreadcrumbLink render={<Link href={crumb.href} />}>
                                            {crumb.title}
                                        </BreadcrumbLink>
                                    ) : (
                                        <span>{crumb.title}</span>
                                    )}
                                </BreadcrumbItem>
                            </Fragment>
                        ))}
                    </BreadcrumbList>
                </Breadcrumb>
            )}
            <div className="ml-auto flex items-center gap-2">
                <DatabaseNotificationsTrigger />
                <NavUser placement="topbar" />
            </div>
        </header>
    );
}
