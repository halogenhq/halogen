import { trim } from '@halogenhq/core';
import type { ComponentProps, ReactNode } from 'react';
import { SectionBody } from '@/components/patterns/section';
import { Card, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// A widget's card. A header is as high as one with a chart's controls at its end, so that the charts of a row start level.
export function WidgetFrame({
    heading,
    headingAs: Heading = 'h2',
    description,
    tools,
    children,
}: {
    heading?: string | null;
    headingAs?: 'h2' | 'h5';
    description?: string | null;
    // On a chart's title's line, which is one step smaller, as the chart's card is a part of a row.
    tools?: ReactNode;
    children: ReactNode;
}) {
    return (
        <Card data-halogen-card="" className={cn('h-full', tools && '@container gap-3 py-3')}>
            {tools ? (
                <div className="flex min-h-7 flex-wrap items-center gap-x-4 gap-y-1 px-(--card-spacing)">
                    {heading && <Heading className="min-w-0 truncate text-sm font-medium">{heading}</Heading>}
                    {tools}
                    {description && <p className="basis-full text-sm text-muted-foreground">{description}</p>}
                </div>
            ) : (
                heading && (
                    <CardHeader>
                        {heading && (
                            <CardTitle>
                                <Heading>{heading}</Heading>
                            </CardTitle>
                        )}
                        {description && <CardDescription>{description}</CardDescription>}
                    </CardHeader>
                )
            )}
            <SectionBody>{children}</SectionBody>
        </Card>
    );
}

// The card of an overview's figures, which fill it to its edges under its heading.
export function StatsCard({
    heading,
    headingAs: Heading = 'h2',
    description,
    children,
}: {
    heading?: string | null;
    headingAs?: 'h2' | 'h5';
    description?: string | null;
    children: ReactNode;
}) {
    return (
        <Card data-halogen-card="" className="gap-0 overflow-clip py-0">
            {heading && (
                <CardHeader className="py-2.5">
                    <CardTitle>
                        <Heading>{heading}</Heading>
                    </CardTitle>
                    {description && <CardDescription>{description}</CardDescription>}
                </CardHeader>
            )}
            {children}
        </Card>
    );
}

// As high as a row of figures with a line under each, since only the data says how many there are.
export function StatsLoading({ heading, ...header }: Omit<ComponentProps<typeof StatsCard>, 'children'>) {
    const t = useTranslator();
    return (
        <div role="status" aria-label={trim(t('widgets.loading', { heading: heading ?? '' }))} className="@container">
            <StatsCard heading={heading} {...header}>
                <Skeleton className="mx-3 mt-2.5 mb-3 h-20 @2xl:mx-4 @2xl:mt-3 @2xl:mb-4 @2xl:h-21" />
            </StatsCard>
        </div>
    );
}
