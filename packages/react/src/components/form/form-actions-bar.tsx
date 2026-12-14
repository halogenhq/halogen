import { CircleAlertIcon, CircleCheckIcon, LoaderCircleIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { StickyActionBar } from '@/components/patterns/sticky-action-bar';
import { useTranslator } from '@/lib/i18n';

/** Where the edit page's own save is: running, done, or failed, which leaves the form's changes unsaved. */
export type AutosaveStatus = 'saving' | 'saved' | 'failed';

type Props = {
    /** Whether the bar stays at the bottom of the window while the form runs past it. */
    sticky: boolean;
    /** Whether the form has changes that no save has written. */
    isDirty: boolean;
    autosave?: AutosaveStatus | null;
    /** The form's buttons. */
    children: ReactNode;
};

/**
 * The buttons of a resource's create or edit form, beside a status that says whether the form has unsaved changes and
 * where its autosave is, which a screen reader hears as it changes. A `sticky` bar is the sticky action bar, which stays
 * at the bottom of the window so that a long form saves from anywhere in it, and under which the toasts rise.
 */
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
