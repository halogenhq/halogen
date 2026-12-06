import { MAX_WIDTHS } from '@halogenhq/core';
import { Head, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { BrandLogo, BrandMonogram } from '@/components/brand-logo';
import { RenderHook } from '@/components/render-hook';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import type { LayoutProps } from '@/types';

/**
 * The persistent layout of the login pages, which pass their title and description through `layout`, as wide as the
 * panel's `simplePageMaxContentWidth` (`sm` unless set), with the render hooks of the document.
 */
export default function AuthLayout({ title, description, children }: LayoutProps & { children: ReactNode }) {
    const { panel } = usePage().props;

    return (
        <main className="flex min-h-svh flex-col items-center justify-center gap-6 bg-background p-4 sm:p-6">
            <Head title={`${title} · ${panel.brandName}`} />
            <RenderHook hook="headEnd" />
            {panel.brandLogo ? (
                <BrandLogo panel={panel} />
            ) : (
                <div className="flex items-center gap-2.5 text-sm font-semibold">
                    <BrandMonogram panel={panel} />
                    {panel.brandName}
                </div>
            )}
            <Card className={`w-full ${MAX_WIDTHS[panel.simplePageMaxContentWidth ?? 'sm']}`}>
                <CardHeader className="text-center">
                    <CardTitle className="text-xl leading-7 tracking-[-0.015em]">
                        <h1>{title}</h1>
                    </CardTitle>
                    {description && <CardDescription>{description}</CardDescription>}
                </CardHeader>
                <CardContent>{children}</CardContent>
            </Card>
            <RenderHook hook="bodyEnd" />
        </main>
    );
}
