import type { SaveFailure } from '@halogenhq/core';
import { CircleAlertIcon, CircleCheckIcon, LoaderCircleIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { StickyActionBar } from '@/components/patterns/sticky-action-bar';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The toasts rise above a `sticky` bar, which stays at the bottom of the window while the form runs past it.
export function FormActionsBar({ sticky, children }: { sticky: boolean; children: ReactNode }) {
    return sticky ? (
        <StickyActionBar>{children}</StickyActionBar>
    ) : (
        <div className="flex flex-wrap items-center gap-2">{children}</div>
    );
}

type StatusProps = {
    saving: boolean;
    failure: SaveFailure | null;
    // How many fields have an error.
    errors: number;
    isDirty: boolean;
    saved: boolean;
    onRetry: () => void;
    // Focuses the next field with an error. Without it, the count is a text.
    onNextError?: () => void;
};

const FAILURES = {
    offline: 'resources.form.offline',
    unreachable: 'resources.form.unreachable',
    refused: 'resources.form.not_saved',
} as const;

// The form's one status, at the end of its actions, the first that holds. A screen reader hears it as it changes, and a
// failed save at once.
export function FormStatus({ saving, failure, errors, isDirty, saved, onRetry, onNextError }: StatusProps) {
    const t = useTranslator();
    const failed = !saving && failure;
    const status = () => {
        if (saving) {
            return (
                <>
                    <LoaderCircleIcon aria-hidden="true" className="animate-spin motion-reduce:animate-none" />
                    {t('resources.form.saving')}
                </>
            );
        }
        if (failure) return null;
        if (errors > 0) {
            const count = (
                <>
                    <CircleAlertIcon aria-hidden="true" />
                    {t('forms.layouts.errors', { count: errors })}
                </>
            );
            return onNextError ? (
                <Button
                    type="button"
                    variant="ghost"
                    size="sm"
                    className="h-control-sm text-destructive hover:text-destructive"
                    onClick={onNextError}
                >
                    {count}
                </Button>
            ) : (
                <span className="flex items-center gap-1.5 text-destructive">{count}</span>
            );
        }
        if (isDirty) return t('resources.form.dirty');
        if (!saved) return null;
        return (
            <>
                <CircleCheckIcon aria-hidden="true" className="text-success" />
                {t('resources.form.autosaved')}
            </>
        );
    };
    return (
        <div
            data-form-status=""
            className="ms-auto flex items-center gap-2 text-sm text-muted-foreground [&_svg]:size-4 [&_svg]:shrink-0"
        >
            <div role="status" className="flex items-center gap-1.5">
                {status()}
            </div>
            {failed && (
                <div role="alert" className="flex items-center gap-2 text-destructive">
                    <span className="flex items-center gap-1.5">
                        <CircleAlertIcon aria-hidden="true" />
                        {t(FAILURES[failed])}
                    </span>
                    <Button
                        type="button"
                        variant="outline"
                        size="sm"
                        className={cn('h-control-sm text-foreground', controlSurface)}
                        onClick={onRetry}
                    >
                        {t('network.retry')}
                    </Button>
                </div>
            )}
        </div>
    );
}
