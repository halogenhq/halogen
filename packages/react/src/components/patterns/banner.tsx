import { colorClass, type Color } from '@halogenhq/core';
import { CircleAlertIcon, CircleCheckIcon, InfoIcon, TriangleAlertIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { cn } from '@/lib/cn';

/** A banner's tone. */
export type BannerTone = 'info' | 'success' | 'warning' | 'danger';

const TONES: Record<BannerTone, { color: Color; icon: typeof InfoIcon }> = {
    info: { color: 'info', icon: InfoIcon },
    success: { color: 'success', icon: CircleCheckIcon },
    warning: { color: 'warning', icon: TriangleAlertIcon },
    danger: { color: 'danger', icon: CircleAlertIcon },
};

/**
 * A message across its region in its tone's surface, with its icon, title and text, and its actions at the end. A
 * warning or a danger banner is an alert, which a screen reader reads as it appears; the others are a status.
 */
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
        <div
            role={tone === 'warning' || tone === 'danger' ? 'alert' : 'status'}
            data-tone={tone}
            className={cn('status-banner', colorClass(color, 'surface'), className)}
        >
            <Icon aria-hidden="true" />
            <div className="min-w-0">
                {title && <p className="status-banner-title">{title}</p>}
                {children}
            </div>
            {actions && <div data-banner-actions="">{actions}</div>}
        </div>
    );
}
