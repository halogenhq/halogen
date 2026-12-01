import { Link } from '@inertiajs/react';
import { Fragment } from 'react';
import { Separator } from '@/components/ui/separator';
import { SidebarTrigger } from '@/components/ui/sidebar';

export type BreadcrumbItem = { title: string; href?: string };

export function AppSidebarHeader({ breadcrumbs }: { breadcrumbs: BreadcrumbItem[] }) {
    return (
        <header className="flex h-14 shrink-0 items-center gap-2 border-b px-4">
            <SidebarTrigger className="-ml-1" />
            <Separator orientation="vertical" className="mr-2 data-vertical:h-4" />
            <nav aria-label="Breadcrumb" className="flex items-center gap-1.5 text-sm text-muted-foreground">
                {breadcrumbs.map((item, index) => (
                    <Fragment key={index}>
                        {index > 0 && <span>/</span>}
                        {item.href ? (
                            <Link href={item.href} className="hover:text-foreground">
                                {item.title}
                            </Link>
                        ) : (
                            <span className="text-foreground">{item.title}</span>
                        )}
                    </Fragment>
                ))}
            </nav>
        </header>
    );
}
