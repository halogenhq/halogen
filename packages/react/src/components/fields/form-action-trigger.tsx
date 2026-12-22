import { colorClass, type FormAction, type FormStore, type RecordActionState } from '@halogenhq/core';
import { useId, useRef, useState } from 'react';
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
import { controlSurface } from '@/components/fields/control-state';
import { PendingLabel } from '@/components/submit-button';
import { InputGroupButton } from '@/components/ui/input-group';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useFormSelector } from '@/hooks/use-form-store';
import { cn } from '@/lib/cn';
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
    const runningAction = useFormSelector(store, (form) => form.runningAction);
    const running = runningAction === action.name;
    const waiting = { ...state, disabled: state.disabled || (runningAction !== null && !running) };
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
                hint={place === 'hint'}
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
    const heading = useRef<HTMLHeadingElement>(null);
    const headingId = useId();
    const submit = useRef<HTMLButtonElement>(null);
    const danger = action.color === 'danger';
    return (
        <AlertDialog open={open} onOpenChange={onOpenChange}>
            <AlertDialogContent
                className="modal"
                initialFocus={() => (danger ? heading.current : submit.current)}
                {...(!action.modalDescription && { 'aria-describedby': headingId })}
            >
                <AlertDialogHeader>
                    <AlertDialogTitle ref={heading} id={headingId} tabIndex={-1} className="outline-none">
                        {action.modalHeading ?? actionLabel(action, t)}
                    </AlertDialogTitle>
                    {action.modalDescription && (
                        <AlertDialogDescription>{action.modalDescription}</AlertDialogDescription>
                    )}
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel className={cn('h-control', controlSurface)}>
                        {t('actions.cancel')}
                    </AlertDialogCancel>
                    <AlertDialogAction
                        ref={submit}
                        className={cn('h-control', colorClass(action.color ?? 'primary', 'solid'))}
                        onClick={onConfirm}
                    >
                        {action.modalSubmitActionLabel ?? actionLabel(action, t)}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
