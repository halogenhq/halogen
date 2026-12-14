import { colorClass, type FormAction, type FormStore, type RecordActionState } from '@halogenhq/core';
import { LoaderCircleIcon } from 'lucide-react';
import { useRef, useState } from 'react';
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
import { InputGroupButton } from '@/components/ui/input-group';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

/** Where a form action shows: beside a field's hint, inside its input's box, or in a row of its own. */
type Place = 'hint' | 'affix' | 'row';

/**
 * The trigger of a form action: a link beside a hint, a small button inside an input's box, and a button in a row,
 * unless the action says how it shows. While an action runs on the server, its trigger spins and the others wait. An
 * action that `requiresConfirmation` asks first, and one that the policy denies with `authorizationNotification` shows
 * the denial as a toast instead of running.
 */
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
                inline={place === 'hint'}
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
    const submit = useRef<HTMLButtonElement>(null);
    const danger = action.color === 'danger';
    return (
        <AlertDialog open={open} onOpenChange={onOpenChange}>
            <AlertDialogContent className="modal" initialFocus={() => (danger ? heading.current : submit.current)}>
                <AlertDialogHeader>
                    <AlertDialogTitle ref={heading} tabIndex={-1} className="outline-none">
                        {action.modalHeading ?? actionLabel(action, t)}
                    </AlertDialogTitle>
                    <AlertDialogDescription>
                        {action.modalDescription ?? t('actions.modal.confirmation')}
                    </AlertDialogDescription>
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
