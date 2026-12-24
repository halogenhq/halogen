import type { ReactNode } from 'react';
import { InCard } from '@/components/patterns/section';
import { Card, CardContent, CardFooter } from '@/components/ui/card';

// The card of a form that shares its page with others, with the form's own buttons in its footer. Its sections draw no
// card of their own.
export function FormCard({ footer, children }: { footer: ReactNode; children: ReactNode }) {
    return (
        <Card data-halogen-card="" className="overflow-visible">
            <CardContent className="min-w-0">
                <InCard value>{children}</InCard>
            </CardContent>
            <CardFooter className="flex-wrap gap-2">{footer}</CardFooter>
        </Card>
    );
}
