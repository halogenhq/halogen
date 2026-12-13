import { MAX_WIDTHS } from '@halogenhq/core';
import { Head, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { BrandLogo, BrandMonogram } from '@/components/brand-logo';
import { RenderHook } from '@/components/render-hook';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import type { LayoutProps } from '@/types';

export default function AuthLayout({ title, description, children }: LayoutProps & { children: ReactNode }) {
    const { panel } = usePage().props;

    return (
        <main
            data-halogen-density={panel.density}
            className="flex min-h-svh flex-col items-center justify-center gap-region bg-background p-page"
        >
            <Head title={`${title} · ${panel.brandName}`} />
            <RenderHook hook="headEnd" />
            {panel.brandLogo ? (
                <BrandLogo panel={panel} />
            ) : (
                <div className="flex items-center gap-2.5 text-label font-semibold">
                    <BrandMonogram panel={panel} />
                    {panel.brandName}
                </div>
            )}
            <Card
                data-halogen-card=""
                data-halogen-auth-card=""
                className={`auth-card w-full ${MAX_WIDTHS[panel.simplePageMaxContentWidth ?? 'sm']}`}
            >
                <CardHeader>
                    <CardTitle>
                        <h1 className="page-title">{title}</h1>
                    </CardTitle>
                    {description && <p className="page-description">{description}</p>}
                </CardHeader>
                <CardContent>{children}</CardContent>
            </Card>
            <RenderHook hook="bodyEnd" />
        </main>
    );
}
