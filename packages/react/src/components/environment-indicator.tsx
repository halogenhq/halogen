import { colorClass } from '@halogenhq/core';
import { StatusBadge } from '@/components/patterns/status-badge';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

// The line along the top of the window, over the bar that sticks there. It is fixed, so it moves nothing of the page,
// and the badge says in words what its color does.
export function EnvironmentLine() {
    const { environment } = usePanel();
    if (!environment) return null;
    return (
        <div
            aria-hidden="true"
            data-halogen-environment="line"
            data-halogen-color={environment.color}
            className={cn(
                'pointer-events-none fixed inset-x-0 top-0 z-shell h-0.75 bg-current',
                colorClass(environment.color, 'solidText'),
            )}
        />
    );
}

// `chip` styles the badge that the eye reads, so that one hidden from it still names the environment to a screen reader.
export function EnvironmentBadge({ className, chip }: { className?: string; chip?: string }) {
    const { environment } = usePanel();
    const t = useTranslator();
    if (!environment) return null;
    return (
        <span data-halogen-environment="badge" className={cn('flex max-w-40 min-w-0', className)}>
            <span className="sr-only">{t('layout.environment', { name: environment.label })}</span>
            <span aria-hidden="true" className={cn('flex min-w-0', chip)}>
                <StatusBadge color={environment.color}>{environment.label}</StatusBadge>
            </span>
        </span>
    );
}
