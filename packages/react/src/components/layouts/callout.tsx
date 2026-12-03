import { cn } from 'cn';
import { CircleAlertIcon, CircleCheckIcon, CircleXIcon, InfoIcon, type LucideIcon } from 'lucide-react';
import { Icon } from '@/components/icon';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { useTranslator, type MessageKey } from '@/lib/i18n';
import type { Callout, Color, Status } from '@/types';

const statusIcons: Record<Status, LucideIcon> = {
    success: CircleCheckIcon,
    warning: CircleAlertIcon,
    danger: CircleXIcon,
    info: InfoIcon,
};

/** What screen readers hear before the heading. */
const statusLabels: Record<Status, MessageKey> = {
    success: 'forms.callout.statuses.success',
    warning: 'forms.callout.statuses.warning',
    danger: 'forms.callout.statuses.danger',
    info: 'forms.callout.statuses.info',
};

/** The notice's border, background and heading in its color, which its icon takes too. */
const colors: Record<Color, string> = {
    primary: 'border-primary/30 bg-primary/5 text-primary',
    gray: 'bg-muted/50',
    success: 'border-emerald-600/30 bg-emerald-600/5 text-emerald-700 dark:border-emerald-500/30 dark:text-emerald-400',
    warning: 'border-amber-500/40 bg-amber-500/10 text-amber-700 dark:text-amber-400',
    danger: 'border-destructive/30 bg-destructive/5 text-destructive',
    info: 'border-sky-600/30 bg-sky-600/5 text-sky-700 dark:border-sky-500/30 dark:text-sky-400',
};

/**
 * A notice with the callout's icon, heading and description, in its color: the status's unless it sets its own, or
 * else gray. Screen readers hear the status before the heading. It is a note, not an alert, so that showing it as the
 * user edits the form doesn't interrupt them.
 */
export function CalloutView({ component }: { component: Callout }) {
    const { heading, description, status } = component;
    const t = useTranslator();
    const color = component.color ?? status ?? 'gray';
    const StatusIcon = status ? statusIcons[status] : undefined;
    return (
        <Alert role="note" className={cn(colors[color])}>
            {component.icon ? (
                <Icon name={component.icon} aria-hidden="true" />
            ) : (
                StatusIcon && <StatusIcon aria-hidden="true" />
            )}
            <AlertTitle role="heading" aria-level={3}>
                {status && <span className="sr-only">{t(statusLabels[status])} </span>}
                {heading}
            </AlertTitle>
            {/* The muted gray loses 4.5:1 against a tinted background. */}
            {description && <AlertDescription className="text-foreground/80">{description}</AlertDescription>}
        </Alert>
    );
}
