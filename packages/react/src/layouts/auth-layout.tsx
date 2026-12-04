import { Head, usePage } from '@inertiajs/react';
import { HexagonIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { BrandLogo } from '@/components/brand-logo';
import { RenderHook } from '@/components/render-hook';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { MAX_WIDTHS } from '@/lib/width';
import type { LayoutProps } from '@/types';

/**
 * The persistent layout of the login pages, which pass their title and description through `layout`, as wide as the
 * panel's `simplePageMaxContentWidth` (`sm` unless set), with the render hooks of the document.
 */
export default function AuthLayout({ title, description, children }: LayoutProps & { children: ReactNode }) {
    const { panel } = usePage().props;

    return (
        <main className="flex min-h-svh flex-col items-center justify-center gap-6 bg-muted p-6">
            <Head title={`${title} · ${panel.brandName}`} />
            <RenderHook hook="headEnd" />
            {panel.brandLogo ? (
                <BrandLogo panel={panel} />
            ) : (
                <div className="flex items-center gap-2 font-semibold">
                    <div className="flex size-8 items-center justify-center rounded-lg bg-primary text-primary-foreground">
                        <HexagonIcon className="size-4" />
                    </div>
                    {panel.brandName}
                </div>
            )}
            <Card className={`w-full ${MAX_WIDTHS[panel.simplePageMaxContentWidth ?? 'sm']}`}>
                <CardHeader className="text-center">
                    <CardTitle className="text-xl">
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
