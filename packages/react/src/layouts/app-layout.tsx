import { Head, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { AppSidebar } from '@/components/app-sidebar';
import { AppSidebarHeader } from '@/components/app-sidebar-header';
import { SidebarInset, SidebarProvider } from '@/components/ui/sidebar';
import type { LayoutProps } from '@/types';

/**
 * The persistent layout of the panel's pages: the sidebar stays mounted across visits. Each page passes its title,
 * breadcrumbs and header actions through its `layout` property.
 */
export default function AppLayout({
    title,
    breadcrumbs = [],
    actions,
    children,
}: LayoutProps & { children: ReactNode }) {
    const { panel } = usePage().props;

    return (
        <SidebarProvider>
            <Head title={`${title} · ${panel.brandName}`} />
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
