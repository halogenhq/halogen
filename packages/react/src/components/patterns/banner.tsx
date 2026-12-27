import { colorClass, type Color } from '@halogenhq/core';
import { CircleAlertIcon, CircleCheckIcon, InfoIcon, TriangleAlertIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { cn } from '@/lib/cn';

export type BannerTone = 'info' | 'success' | 'warning' | 'danger';

const TONES: Record<BannerTone, { color: Color; icon: typeof InfoIcon }> = {
    info: { color: 'info', icon: InfoIcon },
    success: { color: 'success', icon: CircleCheckIcon },
    warning: { color: 'warning', icon: TriangleAlertIcon },
    danger: { color: 'danger', icon: CircleAlertIcon },
};

// A message across its region in its tone's surface, with its icon, title and text, and its actions at the end. A
// warning or a danger banner is an alert, which a screen reader reads as it appears; the others are a status.
export function Banner({
    tone = 'info',
    title,
    actions,
    className,
    children,
}: {
    tone?: BannerTone;
    title?: ReactNode;
    actions?: ReactNode;
    className?: string;
    children?: ReactNode;
}) {
    const { color, icon: Icon } = TONES[tone];
    return (
        <Alert
            role={tone === 'warning' || tone === 'danger' ? 'alert' : 'status'}
            data-tone={tone}
            className={cn(colorClass(color, 'surface'), className)}
        >
            <div className="flex min-w-0 flex-wrap items-center gap-x-4 gap-y-2">
                {/* The icon stands by the text's first line, however tall the actions make the row. */}
                <div className="flex min-w-0 grow basis-64 gap-2">
                    <Icon aria-hidden="true" className="mt-0.5 size-4 shrink-0" />
                    <div className="min-w-0 flex-1">
                        {title && <AlertTitle>{title}</AlertTitle>}
                        {/* The muted gray loses 4.5:1 against a tinted background. */}
                        {children && <AlertDescription className="text-current">{children}</AlertDescription>}
                    </div>
                </div>
                {actions && <div className="ms-auto flex flex-wrap gap-2">{actions}</div>}
            </div>
        </Alert>
    );
}
