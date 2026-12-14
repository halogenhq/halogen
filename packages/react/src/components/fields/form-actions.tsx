import type { FormAction, FormStore } from '@halogenhq/core';
import { createContext, lazy, useContext } from 'react';
import { Suspense } from '@/components/suspense';
import { InputGroupAddon } from '@/components/ui/input-group';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';

/**
 * The store of the form whose fields render, which their actions run on. A repeater's and a builder's items show no
 * action, so their fields read the form's own store.
 */
const FormStoreContext = createContext<FormStore | null>(null);

export const FormActionsProvider = FormStoreContext.Provider;

export function useIsViewPage() {
    return useContext(FormStoreContext)?.operation === 'view';
}

// The triggers, with the action's menu, tooltip and confirmation, load with the first form action that shows, so that a
// form without actions, such as the login form, loads none of them.
const FormActionTrigger = lazy(() =>
    import('@/components/fields/form-action-trigger').then((module) => ({ default: module.FormActionTrigger })),
);

/** The actions of `actions` that the page shows, as triggers in `place`, or nothing when it shows none. */
function useShown(actions: FormAction[] | null | undefined) {
    const store = useContext(FormStoreContext);
    if (!store || !actions?.length) return { store, shown: [] };
    const shown = actions.flatMap((action) => {
        const state = store.actionState(action);
        return state ? [{ action, state }] : [];
    });
    return { store, shown };
}

/** A field's hint actions, at the end of its label's row. */
export function HintActions({ actions }: { actions?: FormAction[] | null }) {
    const { store, shown } = useShown(actions);
    if (!store || shown.length === 0) return null;
    return (
        <span className="flex items-center gap-2">
            <Suspense fallback={<Skeleton className="h-5 w-16" />}>
                {shown.map(({ action, state }) => (
                    <FormActionTrigger key={action.name} action={action} state={state} store={store} place="hint" />
                ))}
            </Suspense>
        </span>
    );
}

/** A text input's prefix or suffix actions, inside its box, before or after its input as `align` says. */
export function AffixActions({
    actions,
    align,
}: {
    actions?: FormAction[] | null;
    align: 'inline-start' | 'inline-end';
}) {
    const { store, shown } = useShown(actions);
    if (!store || shown.length === 0) return null;
    return (
        <InputGroupAddon align={align}>
            <Suspense fallback={<Skeleton className="size-6" />}>
                {shown.map(({ action, state }) => (
                    <FormActionTrigger key={action.name} action={action} state={state} store={store} place="affix" />
                ))}
            </Suspense>
        </InputGroupAddon>
    );
}

/** Whether a text input shows any of `actions` inside its box, which then has one. */
export function useHasAffixActions(...actions: (FormAction[] | null | undefined)[]) {
    const store = useContext(FormStoreContext);
    return !!store && actions.some((list) => list?.some((action) => store.actionState(action)));
}

/** A row of form actions, such as one among the form's components or in a section's header, which writes nothing. */
export function ActionsRow({ actions, className }: { actions: FormAction[]; className?: string }) {
    const { store, shown } = useShown(actions);
    if (!store || shown.length === 0) return null;
    return (
        <div className={cn('flex flex-wrap items-center gap-2', className)}>
            <Suspense fallback={<Skeleton className="h-control w-24" />}>
                {shown.map(({ action, state }) => (
                    <FormActionTrigger key={action.name} action={action} state={state} store={store} place="row" />
                ))}
            </Suspense>
        </div>
    );
}
