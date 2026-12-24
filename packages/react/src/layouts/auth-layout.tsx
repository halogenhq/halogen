import { MAX_WIDTHS } from '@halogenhq/core';
import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { BrandLogo, BrandMonogram } from '@/components/brand-logo';
import { ErrorBoundary } from '@/components/error-boundary';
import { EnvironmentBadge, EnvironmentLine } from '@/components/environment-indicator';
import { PageFailed } from '@/components/page-failed';
import { RenderHook } from '@/components/render-hook';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { cn } from '@/lib/cn';
import { PanelProvider, usePanel } from '@/lib/panel-context';
import type { LayoutProps } from '@/types';

type Props = LayoutProps & { children: ReactNode };

export default function AuthLayout(props: Props) {
    return (
        <PanelProvider>
            <Shell {...props} />
        </PanelProvider>
    );
}

function Shell({ title, description, children }: Props) {
    const panel = usePanel();

    return (
        <main
            data-halogen-density={panel.density}
            className="flex min-h-svh flex-col items-center justify-center gap-region bg-background p-page"
        >
            <Head title={`${title} · ${panel.brandName}`} />
            <RenderHook hook="headEnd" />
            <div
                className={cn(
                    'flex w-full flex-col items-start gap-region',
                    MAX_WIDTHS[panel.simplePageMaxContentWidth ?? 'sm'],
                )}
            >
                <div className="flex w-full items-center justify-between gap-2">
                    {panel.brandLogo ? (
                        <BrandLogo panel={panel} />
                    ) : (
                        <div className="flex items-center gap-2.5 text-label font-semibold">
                            <BrandMonogram panel={panel} />
                            {panel.brandName}
                        </div>
                    )}
                    <EnvironmentBadge />
                </div>
                <Card data-halogen-card="" data-halogen-auth-card="" className="auth-card w-full">
                    <CardHeader>
                        <CardTitle>
                            <h1 className="page-title wrap-anywhere">{title}</h1>
                        </CardTitle>
                        {description && (
                            <p className="mt-1 text-sm text-pretty wrap-anywhere text-muted-foreground">
                                {description}
                            </p>
                        )}
                    </CardHeader>
                    <CardContent className="flex flex-col gap-5">
                        <ErrorBoundary resetKey={title} fallback={(retry) => <PageFailed retry={retry} />}>
                            {children}
                        </ErrorBoundary>
                    </CardContent>
                </Card>
            </div>
            <EnvironmentLine />
            <RenderHook hook="bodyEnd" />
        </main>
    );
}
