import { CircleAlertIcon, CircleCheckIcon, LoaderCircleIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { StickyActionBar } from '@/components/patterns/sticky-action-bar';
import { useTranslator } from '@/lib/i18n';

// A failed save leaves the form's changes unsaved.
export type AutosaveStatus = 'saving' | 'saved' | 'failed';

type Props = {
    // Stays at the bottom of the window while the form runs past it.
    sticky: boolean;
    isDirty: boolean;
    autosave?: AutosaveStatus | null;
    children: ReactNode;
};

// A screen reader hears the status as it changes. The toasts rise above a `sticky` bar.
export function FormActionsBar({ sticky, isDirty, autosave, children }: Props) {
    const t = useTranslator();
    const status =
        autosave === 'saving'
            ? {
                  icon: <LoaderCircleIcon aria-hidden="true" className="animate-spin motion-reduce:animate-none" />,
                  text: t('resources.form.autosaving'),
              }
            : autosave === 'failed'
              ? {
                    icon: <CircleAlertIcon aria-hidden="true" className="text-danger" />,
                    text: t('resources.form.autosave_failed'),
                }
              : isDirty
                ? { icon: null, text: t('resources.form.dirty') }
                : autosave === 'saved'
                  ? {
                        icon: <CircleCheckIcon aria-hidden="true" className="text-success" />,
                        text: t('resources.form.autosaved'),
                    }
                  : null;
    const content = (
        <>
            {children}
            <p role="status" className="ms-auto flex items-center gap-1.5 text-sm text-muted-foreground [&_svg]:size-4">
                {status?.icon}
                {status?.text}
            </p>
        </>
    );
    return sticky ? (
        <StickyActionBar>{content}</StickyActionBar>
    ) : (
        <div className="flex flex-wrap items-center gap-2">{content}</div>
    );
}
