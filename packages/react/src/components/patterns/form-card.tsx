import type { ReactNode } from 'react';
import { InCard } from '@/components/patterns/section';
import { Card, CardContent, CardFooter } from '@/components/ui/card';

type Props = {
    footer?: ReactNode;
    // Sets the sections' titles on the page, beside the card once the form is wide enough for both and in it before.
    titlesBeside?: boolean;
    children: ReactNode;
};

// The card that holds a whole form, with the form's own buttons in its footer. Its sections draw no card of their own.
export function FormCard({ footer, titlesBeside = false, children }: Props) {
    if (titlesBeside) {
        // A title is as high as its section's row, so the card lies under the rows, in their second column.
        return (
            <div className="relative grid grid-cols-1 gap-x-6 text-sm [--card-spacing:--spacing(4)] @3xl/field-group:grid-cols-[minmax(12rem,1fr)_minmax(0,48rem)]">
                <Card data-halogen-card="" className="absolute inset-0 @3xl/field-group:col-start-2" />
                <CardContent className="relative col-span-full min-w-0 py-(--card-spacing) @3xl/field-group:px-0">
                    <InCard value="beside">{children}</InCard>
                </CardContent>
                {footer && (
                    <CardFooter className="relative flex-wrap gap-2 @3xl/field-group:col-start-2">{footer}</CardFooter>
                )}
            </div>
        );
    }
    return (
        <Card data-halogen-card="" className="overflow-visible">
            <CardContent className="min-w-0">
                <InCard value>{children}</InCard>
            </CardContent>
            {footer && <CardFooter className="flex-wrap gap-2">{footer}</CardFooter>}
        </Card>
    );
}
