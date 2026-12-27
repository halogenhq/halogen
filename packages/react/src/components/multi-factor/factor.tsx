import { isConfirmationRequired } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { useEffect, type ReactNode } from 'react';
import { StatusBadge } from '@/components/patterns/status-badge';
import { useJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';

// A wrong code leaves the dialog open, and the page's props then show the new state of each factor.
export const VISIT = { preserveScroll: true, preserveState: true } as const;

// The icon stays beside the name at every width, and the buttons go under the text in a narrow card.
export function Factor(props: {
    icon: ReactNode;
    title: string;
    description?: string;
    isEnabled?: boolean;
    details?: ReactNode;
    // Under both, as wide as the row.
    rows?: ReactNode;
    children: ReactNode;
}) {
    const t = useTranslator();
    return (
        <div className="flex items-start gap-3 px-(--card-spacing) py-4 first:pt-0 last:pb-0">
            <span className="mt-0.5 text-muted-foreground" aria-hidden>
                {props.icon}
            </span>
            <div className="flex min-w-0 flex-1 flex-col gap-3">
                <div className="flex flex-col gap-3 @lg:flex-row @lg:items-start">
                    <div className="flex min-w-0 flex-1 flex-col gap-1">
                        <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
                            <span className="text-sm font-medium">{props.title}</span>
                            {props.isEnabled !== undefined && (
                                <StatusBadge color={props.isEnabled ? 'success' : 'gray'}>
                                    {t(props.isEnabled ? 'auth.multi_factor.on' : 'auth.multi_factor.off')}
                                </StatusBadge>
                            )}
                        </div>
                        {props.description && <p className="text-sm text-muted-foreground">{props.description}</p>}
                        {props.details}
                    </div>
                    <div className="flex flex-wrap gap-2">{props.children}</div>
                </div>
                {props.rows}
            </div>
        </div>
    );
}

// What a dialog asks for as it opens. A user who hasn't confirmed it's them recently goes to the confirm page before they
// enter anything.
export function useSetUp<T>(url: string | null, confirmUrl: string) {
    const { data, error, reload } = useJson<T>(url);
    const confirms = isConfirmationRequired(error);
    useEffect(() => {
        if (confirms) router.visit(confirmUrl);
    }, [confirms, confirmUrl]);
    return { data, failed: error !== undefined && !confirms, reload };
}
