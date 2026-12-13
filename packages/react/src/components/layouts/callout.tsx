import { colorClass, type Callout, type MessageKey, type Status } from '@halogenhq/core';
import { CircleAlertIcon, CircleCheckIcon, CircleXIcon, InfoIcon, type LucideIcon } from 'lucide-react';
import { ActionsRow } from '@/components/fields/form-actions';
import { Icon } from '@/components/icon';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { cn } from '@/lib/cn';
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

/**
 * A notice with the callout's icon, heading and description on the colour's surface (core's colour map), which its
 * icon takes too: the status's colour unless it sets its own, or else gray. Screen readers hear the status before the heading. It is a note, not an alert, so that showing it as the
 * user edits the form doesn't interrupt them. Its control actions sit at the end of the heading's row and its footer
 * actions under the description, and both run on the form's state.
 */
export function CalloutView({ component }: { component: Callout }) {
    const { heading, description, status } = component;
    const t = useTranslator();
    const color = component.color ?? status ?? 'gray';
    const StatusIcon = status ? statusIcons[status] : undefined;
    return (
        // The control actions' small buttons (h-7) sit over the heading's row, so the callout keeps their height
        // between its insets (py-2) when the heading alone would be shorter.
        <Alert
            role="note"
            className={cn(colorClass(color, 'surface'), !!component.controlActions?.length && 'min-h-11')}
        >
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
