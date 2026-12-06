import type { FormAction, FormStore, RecordActionState } from '@halogenhq/core';
import { cn } from 'cn';
import { LoaderCircleIcon } from 'lucide-react';
import { createContext, useContext, useRef, useState } from 'react';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { ActionIcon, actionLabel } from '@/components/actions/builtin-actions';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { InputGroupAddon, InputGroupButton } from '@/components/ui/input-group';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

/**
 * The store of the form whose fields render, which their actions run on. A repeater's and a builder's items show no
 * action, so their fields read the form's own store.
 */
const FormStoreContext = createContext<FormStore | null>(null);

export const FormActionsProvider = FormStoreContext.Provider;

/** Where actions show: beside a field's hint, inside its input's box, or in a row of their own. */
type Place = 'hint' | 'affix' | 'row';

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
            {shown.map(({ action, state }) => (
                <FormActionTrigger key={action.name} action={action} state={state} store={store} place="hint" />
            ))}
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
            {shown.map(({ action, state }) => (
                <FormActionTrigger key={action.name} action={action} state={state} store={store} place="affix" />
            ))}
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
            {shown.map(({ action, state }) => (
                <FormActionTrigger key={action.name} action={action} state={state} store={store} place="row" />
            ))}
        </div>
    );
}

/**
 * The trigger of a form action: a link beside a hint, a small button inside an input's box, and a button in a row,
 * unless the action says how it shows. While an action runs on the server, its trigger spins and the others wait. An
 * action that `requiresConfirmation` asks first, and one that the policy denies with `authorizationNotification` shows
 * the denial as a toast instead of running.
 */
function FormActionTrigger({
    action,
    state,
    store,
    place,
}: {
    action: FormAction;
    state: RecordActionState;
    store: FormStore;
    place: Place;
}) {
    const [confirming, setConfirming] = useState(false);
    const running = store.runningAction === action.name;
    const waiting = { ...state, disabled: state.disabled || (store.runningAction !== null && !running) };
    const run = () => {
        if (state.authorizationNotification)
            return void toast({ status: 'danger', title: state.authorizationNotification });
        if (action.requiresConfirmation) setConfirming(true);
        else store.runAction(action);
    };
    const trigger =
        place === 'affix' ? (
            <AffixTrigger action={action} state={waiting} running={running} onRun={run} />
        ) : (
            <ActionTrigger
                action={action}
                state={waiting}
                view={place === 'hint' ? 'link' : 'button'}
                running={running}
                onRun={run}
            />
        );
    return (
        <>
            {trigger}
            {action.requiresConfirmation && (
                <ConfirmationDialog
                    action={action}
                    open={confirming}
                    onOpenChange={setConfirming}
                    onConfirm={() => {
                        setConfirming(false);
                        store.runAction(action);
                    }}
                />
            )}
        </>
    );
}

/**
 * An action's button inside an input's box: its icon alone, named by its label, unless the action shows as a button
 * or a link, or has no icon. A disabled one stays focusable, so that its tooltip can tell why.
 */
function AffixTrigger({
    action,
    state,
    running,
    onRun,
}: {
    action: FormAction;
    state: RecordActionState;
    running: boolean;
    onRun: () => void;
}) {
    const t = useTranslator();
    const label = actionLabel(action, t);
    const iconOnly = action.view === 'iconButton' || (!action.view && !!action.icon);
    const tooltip = state.tooltip ?? action.tooltip ?? (iconOnly ? label : undefined);
    const trigger = (
        <InputGroupButton
            size={iconOnly ? 'icon-xs' : 'xs'}
            aria-label={iconOnly ? label : undefined}
            disabled={state.disabled === true || running}
            focusableWhenDisabled
            aria-busy={running || undefined}
            className="data-disabled:cursor-not-allowed data-disabled:opacity-50"
            onClick={onRun}
        >
            {running ? <LoaderCircleIcon className="animate-spin" /> : <ActionIcon action={action} />}
            {!iconOnly && label}
        </InputGroupButton>
    );
    if (!tooltip) return trigger;
    return (
        <Tooltip>
            <TooltipTrigger render={trigger} />
            <TooltipContent>{tooltip}</TooltipContent>
        </Tooltip>
    );
}

/**
 * Asks to confirm an action before it runs, as a record action's confirmation does: the heading names the action, the
 * description asks whether to go on unless the action words its own, the button says what it does, and the focus
 * starts on the button, or on the heading for a danger action.
 */
function ConfirmationDialog({
    action,
    open,
    onOpenChange,
    onConfirm,
}: {
    action: FormAction;
    open: boolean;
    onOpenChange: (open: boolean) => void;
    onConfirm: () => void;
}) {
    const t = useTranslator();
    const heading = useRef<HTMLHeadingElement>(null);
    const submit = useRef<HTMLButtonElement>(null);
    const danger = action.color === 'danger';
    return (
        <AlertDialog open={open} onOpenChange={onOpenChange}>
            <AlertDialogContent initialFocus={() => (danger ? heading.current : submit.current)}>
                <AlertDialogHeader>
                    <AlertDialogTitle ref={heading} tabIndex={-1} className="outline-none">
                        {action.modalHeading ?? actionLabel(action, t)}
                    </AlertDialogTitle>
                    <AlertDialogDescription>
                        {action.modalDescription ?? t('actions.modal.confirmation')}
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>{t('actions.cancel')}</AlertDialogCancel>
                    <AlertDialogAction
                        ref={submit}
                        variant={danger ? 'destructive' : 'default'}
                        color={danger ? undefined : (action.color ?? undefined)}
                        onClick={onConfirm}
                    >
                        {action.modalSubmitActionLabel ?? actionLabel(action, t)}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
