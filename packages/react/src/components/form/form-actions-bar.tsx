import type { SaveFailure } from '@halogenhq/core';
import { CircleAlertIcon, CircleCheckIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { PageActionsSlot } from '@/components/patterns/page-header';
import { StickyActionBar } from '@/components/patterns/sticky-action-bar';
import { Spinner } from '@/components/patterns/spinner';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';

// The toasts rise above a `sticky` bar, which stays at the bottom of the window while the form runs past it. On a phone
// it holds the page's other actions too, behind their menu.
export function FormActionsBar({
    sticky,
    className,
    children,
}: {
    sticky: boolean;
    // The card's of a `sticky` bar.
    className?: string;
    children: ReactNode;
}) {
    return sticky ? (
        <StickyActionBar className={className}>
            {children}
            <PageActionsSlot />
        </StickyActionBar>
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

// The form's status, at the end of its actions, or over them on a phone: the first that holds, and with the errors that
// the changes aren't saved. A screen reader hears it as it changes, and a failed save at once.
export function FormStatus({ saving, failure, errors, isDirty, saved, onRetry, onNextError }: StatusProps) {
    const t = useTranslator();
    const failed = !saving && failure;
    const status = () => {
        if (saving) {
            return (
                <>
                    <Spinner />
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
            return (
                <>
                    {onNextError ? (
                        <Button
                            type="button"
                            variant="ghost"
                            size="sm"
                            className="text-destructive hover:text-destructive max-sm:-ms-2.75"
                            onClick={onNextError}
                        >
                            {count}
                        </Button>
                    ) : (
                        <span className="flex items-center gap-1.5 text-destructive">{count}</span>
                    )}
                    {isDirty && <span>{t('resources.form.dirty')}</span>}
                </>
            );
        }
        if (isDirty) return t('resources.form.dirty');
        if (!saved) return null;
        return (
            <>
                <CircleCheckIcon aria-hidden="true" className="text-success-text" />
                {t('resources.form.autosaved')}
            </>
        );
    };
    return (
        <div
            data-form-status=""
            // Without a status it takes no line of a phone's bar, and its live region stays.
            className="ms-auto flex items-center gap-2 text-sm text-muted-foreground max-sm:order-first max-sm:basis-full max-sm:has-[>[role=status]:only-child:empty]:absolute [&_svg]:size-4 [&_svg]:shrink-0"
        >
            <div
                role="status"
                className="flex items-center gap-1.5 not-has-[>svg]:gap-3 max-sm:grow max-sm:not-has-[>svg]:justify-between"
            >
                {status()}
            </div>
            {failed && (
                <div role="alert" className="flex items-center gap-2 text-destructive">
                    <span className="flex items-center gap-1.5">
                        <CircleAlertIcon aria-hidden="true" />
                        {t(FAILURES[failed])}
                    </span>
                    <Button type="button" variant="outline" size="sm" className="text-foreground" onClick={onRetry}>
                        {t('network.retry')}
                    </Button>
                </div>
            )}
        </div>
    );
}
