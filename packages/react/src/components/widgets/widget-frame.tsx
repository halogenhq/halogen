import type { ReactNode } from 'react';
import { SectionBody } from '@/components/patterns/section';
import { Card, CardAction, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';

// A widget's card. A chart's controls take the header's end, on the title's own line, so that the charts of a row start
// level.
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
                <CardHeader>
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
