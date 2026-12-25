import { storeAt, type FormAction, type FormSnapshot, type FormStore } from '@halogenhq/core';
import { createContext, useContext, type ReactNode } from 'react';
import type { Place } from '@/components/fields/form-action-trigger';
import { Suspense } from '@/components/suspense';
import { InputGroupAddon } from '@/components/ui/input-group';
import { Skeleton } from '@/components/ui/skeleton';
import { useFormSelector } from '@/hooks/use-form-store';
import { useSnapshot } from '@/hooks/use-snapshot';
import { cn } from '@/lib/cn';
import { lazyExport } from '@/lib/lazy';

// A repeater's and a builder's items show no action, so their fields read the form's own store.
const FormStoreContext = createContext<FormStore | null>(null);

export const FormActionsProvider = FormStoreContext.Provider;

const noForm = { subscribe: () => () => {}, getSnapshot: () => null };

// Whether `holds` of the form around the field, if it has one.
function useFormHolds(holds: (store: FormStore) => boolean) {
    const store = useContext(FormStoreContext);
    return useSnapshot<FormSnapshot | null, boolean>(
        store ?? noForm,
        (form) => !!store && !!form && holds(storeAt(store, form)),
    );
}

export function useIsViewPage() {
    return useFormHolds((store) => store.getSnapshot().operation === 'view');
}

// The triggers, with the action's menu, tooltip and confirmation, load with the first form action that shows, so that a
// form without actions, such as the login form, loads none of them.
const FormActionTrigger = lazyExport(() => import('@/components/fields/form-action-trigger'), 'FormActionTrigger');

// Those that the form shows, each with its state.
export function useShownActions(store: FormStore, actions: FormAction[]) {
    const states = useFormSelector(store, (_, shown) => actions.map((action) => shown.actionState(action)));
    return actions.flatMap((action, index) => {
        const state = states[index];
        return state ? [{ action, state }] : [];
    });
}

type Props = {
    actions?: FormAction[] | null;
    place: Place;
    // What holds each place while the triggers load.
    loadingClass: string;
    children: (triggers: ReactNode) => ReactNode;
};

function FormActions({ actions, ...props }: Props) {
    const store = useContext(FormStoreContext);
    return store && actions?.length ? <Triggers {...props} actions={actions} store={store} /> : null;
}

function Triggers({
    actions,
    store,
    place,
    loadingClass,
    children,
}: Props & { actions: FormAction[]; store: FormStore }) {
    const shown = useShownActions(store, actions);
    if (shown.length === 0) return null;
    return children(
        <Suspense fallback={<Skeleton className={loadingClass} />}>
            {shown.map(({ action, state }) => (
                <FormActionTrigger key={action.name} action={action} state={state} store={store} place={place} />
            ))}
        </Suspense>,
    );
}

export function HintActions({ actions }: { actions?: FormAction[] | null }) {
    return (
        <FormActions actions={actions} place="hint" loadingClass="h-5 w-16">
            {(triggers) => <span className="flex items-center gap-2">{triggers}</span>}
        </FormActions>
    );
}

export function AffixActions({
    actions,
    align,
}: {
    actions?: FormAction[] | null;
    align: 'inline-start' | 'inline-end';
}) {
    return (
        <FormActions actions={actions} place="affix" loadingClass="size-6">
            {(triggers) => <InputGroupAddon align={align}>{triggers}</InputGroupAddon>}
        </FormActions>
    );
}

// The input then has a box.
export function useHasAffixActions(...actions: (FormAction[] | null | undefined)[]) {
    return useFormHolds((store) => actions.some((list) => list?.some((action) => store.actionState(action))));
}

// An action among the form's components or in a section's header writes nothing.
export function ActionsRow({ actions, className }: { actions: FormAction[]; className?: string }) {
    return (
        <FormActions actions={actions} place="row" loadingClass="h-8 w-24">
            {(triggers) => <div className={cn('flex flex-wrap items-center gap-2', className)}>{triggers}</div>}
        </FormActions>
    );
}
