import type { ReactNode } from 'react';
import { SectionBody } from '@/components/patterns/section';
import { Card, CardAction, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';

// A widget's card. A header is as high as one with a chart's controls at its end, so that the charts of a row start level.
export function WidgetFrame({
    heading,
    headingAs: Heading = 'h2',
    description,
    actions,
    children,
}: {
    heading?: string | null;
    headingAs?: 'h2' | 'h5';
    description?: string | null;
    actions?: ReactNode;
    children: ReactNode;
}) {
    return (
        <Card data-halogen-card="" className="h-full">
            {(heading || actions) && (
                <CardHeader className="min-h-7">
                    {heading && (
                        <CardTitle>
                            <Heading>{heading}</Heading>
                        </CardTitle>
                    )}
                    {description && <CardDescription>{description}</CardDescription>}
                    {actions && <CardAction>{actions}</CardAction>}
                </CardHeader>
            )}
            <SectionBody>{children}</SectionBody>
        </Card>
    );
}
