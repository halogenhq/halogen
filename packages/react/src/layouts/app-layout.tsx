import { Head, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { AppSidebar } from '@/components/app-sidebar';
import { AppSidebarHeader, type BreadcrumbItem } from '@/components/app-sidebar-header';
import { SidebarInset, SidebarProvider } from '@/components/ui/sidebar';
import { useFlashToast } from '@/hooks/use-flash-toast';

type Props = { title: string; breadcrumbs?: BreadcrumbItem[]; actions?: ReactNode; children: ReactNode };

export default function AppLayout({ title, breadcrumbs = [], actions, children }: Props) {
    const { panel } = usePage().props;
    useFlashToast();

    return (
        <SidebarProvider>
            <Head title={`${title} · ${panel.brand}`} />
            <AppSidebar />
            <SidebarInset>
                <AppSidebarHeader breadcrumbs={breadcrumbs.length ? breadcrumbs : [{ title }]} />
                <div className="flex flex-1 flex-col gap-6 p-6">
                    <div className="flex items-center justify-between gap-4">
                        <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
                        {actions}
                    </div>
                    {children}
                </div>
            </SidebarInset>
        </SidebarProvider>
    );
}
