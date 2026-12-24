import { MAX_WIDTHS } from '@halogenhq/core';
import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { BrandLogo, BrandMonogram } from '@/components/brand-logo';
import { ErrorBoundary } from '@/components/error-boundary';
import { EnvironmentBadge, EnvironmentLine } from '@/components/environment-indicator';
import { PageFailed } from '@/components/page-failed';
import { RenderHook } from '@/components/render-hook';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { cn } from '@/lib/cn';
import { PanelProvider, usePanel } from '@/lib/panel-context';
import type { LayoutProps } from '@/types';

type Props = LayoutProps & { children: ReactNode };

// The card starts at one height on every page and grows down, so that its title stays from step to step. On a phone it
// has no edge. Its content spaces what a page returns, a render hook's component included, so a page returns a fragment.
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
            data-account-page=""
            className="flex min-h-svh flex-col items-center gap-6 bg-background px-5 pt-12 pb-6 sm:bg-sidebar sm:px-6 sm:pt-[13svh]"
        >
            <Head title={`${title} · ${panel.brandName}`} />
            <RenderHook hook="headEnd" />
            <div
                className={cn(
                    'flex w-full flex-col items-start gap-6',
                    MAX_WIDTHS[panel.simplePageMaxContentWidth ?? 'sm'],
                )}
            >
                <div className="flex w-full items-center justify-between gap-2">
                    {panel.brandLogo ? (
                        <BrandLogo panel={panel} className="min-w-0 object-contain object-left rtl:object-right" />
                    ) : (
                        <div className="flex min-w-0 items-center gap-2.5 text-sm font-semibold wrap-anywhere">
                            <BrandMonogram panel={panel} />
                            {panel.brandName}
                        </div>
                    )}
                    <EnvironmentBadge className="shrink-0" />
                </div>
                <Card
                    data-halogen-card=""
                    data-halogen-auth-card=""
                    className="w-full overflow-visible [--card-spacing:0px] max-sm:rounded-none max-sm:bg-transparent max-sm:ring-0 sm:[--card-spacing:--spacing(6)]"
                >
                    <CardHeader className="max-sm:mt-4 max-sm:mb-6">
                        <CardTitle>
                            <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
                        </CardTitle>
                        {description && <CardDescription>{description}</CardDescription>}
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
