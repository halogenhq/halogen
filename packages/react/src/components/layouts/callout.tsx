import type { Callout, Color, MessageKey, Status } from '@halogenhq/core';
import { cn } from 'cn';
import { CircleAlertIcon, CircleCheckIcon, CircleXIcon, InfoIcon, type LucideIcon } from 'lucide-react';
import { ActionsRow } from '@/components/fields/form-actions';
import { Icon } from '@/components/icon';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { useTranslator } from '@/lib/i18n';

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
    primary: 'border-primary/30 bg-primary-subtle text-primary-text',
    gray: 'bg-gray-subtle text-gray-text',
    success: 'border-success/30 bg-success-subtle text-success-text',
    warning: 'border-warning/40 bg-warning-subtle text-warning-text',
    danger: 'border-danger/30 bg-danger-subtle text-danger-text',
    info: 'border-info/30 bg-info-subtle text-info-text',
};

/**
 * A notice with the callout's icon, heading and description, in its color: the status's unless it sets its own, or
 * else gray. Screen readers hear the status before the heading. It is a note, not an alert, so that showing it as the
 * user edits the form doesn't interrupt them. Its control actions sit at the end of the heading's row and its footer
 * actions under the description, and both run on the form's state.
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
            {!!component.controlActions?.length && (
                <div data-slot="alert-action" className="absolute end-2 top-2">
                    <ActionsRow actions={component.controlActions} />
                </div>
            )}
            {!!component.footerActions?.length && (
                <ActionsRow actions={component.footerActions} className="mt-2 group-has-[>svg]/alert:col-start-2" />
            )}
        </Alert>
    );
}
