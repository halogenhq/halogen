import { Link } from '@inertiajs/react';
import { Fragment } from 'react';
import { DatabaseNotificationsTrigger } from '@/components/database-notifications-trigger';
import { Separator } from '@/components/ui/separator';
import { SidebarTrigger } from '@/components/ui/sidebar';
import { useTranslator } from '@/lib/i18n';
import type { BreadcrumbItem } from '@/types';

export function AppSidebarHeader({ breadcrumbs }: { breadcrumbs: BreadcrumbItem[] }) {
    const t = useTranslator();
    return (
        <header className="flex h-14 shrink-0 items-center gap-2 border-b px-4">
            <SidebarTrigger className="-ml-1" />
            <Separator orientation="vertical" className="mr-2 data-vertical:h-4" />
            <nav
                aria-label={t('layout.breadcrumbs')}
                className="flex items-center gap-1.5 text-sm text-muted-foreground"
            >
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
            <div className="ml-auto">
                <DatabaseNotificationsTrigger />
            </div>
        </header>
    );
}
