import { colorClass, resetFailedParts, type FormAction, type FormStore, type RecordActionState } from '@halogenhq/core';
import { actionLabel } from '@halogenhq/core/action-items';
import { hasForm } from '@halogenhq/core/action-run';
import { useId, useRef, useState } from 'react';
import { startsAction } from '@/components/actions/action-chunks';
import { ActionModal } from '@/components/actions/action-modal';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { ActionIcon } from '@/components/actions/builtin-actions';
import { AlertDialogAction, AlertDialogCancel, AlertDialogContent } from '@/components/patterns/alert-dialog';
import {
    AlertDialog,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { PendingLabel } from '@/components/patterns/button';
import { InCard } from '@/components/patterns/section';
import { InputGroupButton } from '@/components/ui/input-group';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useFormSelector } from '@/hooks/use-form-store';
import { body } from '@/lib/body';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

export type Place = 'hint' | 'affix' | 'row';

// While an action runs on the server, its trigger spins and the others wait.
export function FormActionTrigger({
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
    const [modal, setModal] = useState<{ trigger: HTMLElement; opening: number } | null>(null);
    const [modalOpen, setModalOpen] = useState(false);
    const runningAction = useFormSelector(store, (form) => form.runningAction);
    const running = runningAction === action.name;
    const waiting = { ...state, disabled: state.disabled || (runningAction !== null && !running) };
    const run = (trigger: HTMLElement) => {
        if (state.authorizationNotification)
            return void toast({ status: 'danger', title: state.authorizationNotification });
        if (hasForm(action)) {
            resetFailedParts();
            setModal((last) => ({ trigger, opening: (last?.opening ?? 0) + 1 }));
            setModalOpen(true);
        } else if (action.requiresConfirmation) setConfirming(true);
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
                hint={place === 'hint'}
                running={running}
                onRun={run}
            />
        );
    return (
        <>
            {trigger}
            {modal && (
                // React carries a click in the modal to the field around the trigger, which would take the focus.
                <div role="presentation" className="contents" onClick={(event) => event.stopPropagation()}>
                    <InCard value={false}>
                        <ActionModal
                            key={modal.opening}
                            action={action}
                            url=""
                            name={action.name}
                            resourceUrl=""
                            slug=""
                            options={{ form: store }}
                            open={modalOpen}
                            onOpenChange={setModalOpen}
                            finalFocus={() => (modal.trigger.isConnected ? modal.trigger : null)}
                            onClosed={() => setModal(null)}
                        />
                    </InCard>
                </div>
            )}
            {action.requiresConfirmation && !hasForm(action) && (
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

// A disabled one stays focusable, so that its tooltip can tell why.
function AffixTrigger({
    action,
    state,
    running,
    onRun,
}: {
    action: FormAction;
    state: RecordActionState;
    running: boolean;
    onRun: (trigger: HTMLElement) => void;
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
            {...(hasForm(action) && startsAction(action))}
            onClick={(event) => onRun(event.currentTarget)}
        >
            <PendingLabel pending={running}>
                <ActionIcon action={action} />
                {!iconOnly && label}
            </PendingLabel>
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

// Drawn as a record action's confirmation: the focus starts on the heading of a danger action, so that Enter never runs
// what the user hasn't read yet.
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
    const cancel = useRef<HTMLButtonElement>(null);
    const headingId = useId();
    const submit = useRef<HTMLButtonElement>(null);
    const danger = action.color === 'danger';
    return (
        <AlertDialog open={open} onOpenChange={onOpenChange} container={body}>
            <AlertDialogContent
                initialFocus={() => (danger ? cancel.current : submit.current)}
                {...(!action.modalDescription && { 'aria-describedby': headingId })}
            >
                <AlertDialogHeader>
                    <AlertDialogTitle id={headingId}>{action.modalHeading ?? actionLabel(action, t)}</AlertDialogTitle>
                    {action.modalDescription && (
                        <AlertDialogDescription>{action.modalDescription}</AlertDialogDescription>
                    )}
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel ref={cancel}>{t('actions.cancel')}</AlertDialogCancel>
                    <AlertDialogAction
                        ref={submit}
                        className={action.color ? colorClass(action.color, 'solid') : undefined}
                        onClick={onConfirm}
                    >
                        {action.modalSubmitActionLabel ?? actionLabel(action, t)}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
