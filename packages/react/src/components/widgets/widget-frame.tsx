import type { ReactNode } from 'react';
import { SectionBody } from '@/components/patterns/section';

// The card that a widget shares with a page's sections, at the inset of a small card. A chart's controls take the
// header's end, on the title's own line, so that the charts of a row start level.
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
        <div data-halogen-card="" data-variant="compact" className="section-card h-full">
            {(heading || actions) && (
                <div
                    data-slot="section-header"
                    className="flex min-w-0 flex-wrap items-start justify-between gap-x-4 gap-y-2 px-(--section-inset) pt-(--section-inset)"
                >
                    {heading && (
                        <div className="min-w-0">
                            <Heading className="text-section-title">{heading}</Heading>
                            {description && <p className="mt-0.5 text-sm text-muted-foreground">{description}</p>}
                        </div>
                    )}
                    {actions}
                </div>
            )}
            <SectionBody>{children}</SectionBody>
        </div>
    );
}
