import { router } from '@inertiajs/react';
import { LoaderCircleIcon, TriangleExclamationPointIcon } from 'lucide-react';
import { useState, type ReactNode } from 'react';
import { body, type RunOptions } from '@/components/actions/action-runner';
import { actionLabel, builtinName } from '@/components/actions/builtin-actions';
import { FormRenderer } from '@/components/form-renderer';
import { Icon } from '@/components/icon';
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
import { Button } from '@/components/ui/button';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
} from '@/components/ui/dialog';
import { FieldGroup } from '@/components/ui/field';
import { Sheet, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import { resourceCacheTag } from '@/lib/cache-tags';
import { useFormStore } from '@/lib/form-store';
import { useTranslator, type Translator } from '@/lib/i18n';
import { failed } from '@/lib/writes';
import type { Action, Component, ModalWidth } from '@/types';

/** The classes of each modal width, which override the dialog's and the sheet's own from the `sm` breakpoint up. */
const WIDTHS: Record<ModalWidth, string> = {
    sm: 'sm:max-w-sm!',
    md: 'sm:max-w-md!',
    lg: 'sm:max-w-lg!',
    xl: 'sm:max-w-xl!',
    '2xl': 'sm:max-w-2xl!',
    '3xl': 'sm:max-w-3xl!',
    '4xl': 'sm:max-w-4xl!',
    '5xl': 'sm:max-w-5xl!',
    '6xl': 'sm:max-w-6xl!',
    '7xl': 'sm:max-w-7xl!',
    full: 'sm:max-w-[calc(100%-2rem)]!',
};

export type ActionModalProps = {
    action: Action;
    /** The endpoint that runs the action. */
    url: string;
    /** The resource's URL, under which the modal's relationship selects search their options. */
    resourceUrl: string;
    /** The resource's slug, whose cached pages a run invalidates. */
    slug: string;
    /** A bulk action's selection, the page's wording of the modal, and what follows a run. */
    options: RunOptions;
    open: boolean;
    onOpenChange: (open: boolean) => void;
    /** Where the focus returns when the modal closes: the trigger, or the menu's when a menu item opened it. */
    finalFocus: () => HTMLElement | false;
    /** Runs once the modal has closed and its animation has ended. */
    onClosed: () => void;
};

/**
 * The modal that an action opens before it runs: a confirmation, or the form of its fields, in a dialog or, with
 * `slideOver`, in a sheet at the side of the page. While the action runs, the modal waits with its button spinning.
 * It closes once the action has run, and stays open when it fails: with the fields' errors, or with the danger toast
 * of an error the action halted with, so that the user may try again.
 */
export function ActionModal(props: ActionModalProps) {
    return props.action.schema?.length ? <FormModal {...props} /> : <ConfirmationModal {...props} />;
}

function ConfirmationModal(props: ActionModalProps) {
    const { action, url, slug, options, open, onOpenChange, finalFocus, onClosed } = props;
    const t = useTranslator();
    const [processing, setProcessing] = useState(false);
    const text = modalText(action, options, t);
    const run = () =>
        router.post(url, body(options.selection, {}), {
            ...(options.only && { only: options.only }),
            preserveScroll: true,
            invalidateCacheTags: resourceCacheTag(slug),
            onStart: () => setProcessing(true),
            onFinish: () => setProcessing(false),
            onSuccess: (page) => !failed(page) && succeeded(props),
        });
    return (
        <AlertDialog
            open={open}
            onOpenChange={(next) => !processing && onOpenChange(next)}
            onOpenChangeComplete={(next) => !next && onClosed()}
        >
            <AlertDialogContent className={WIDTHS[action.modalWidth ?? 'md']} finalFocus={finalFocus}>
                <AlertDialogHeader>
                    <ModalIcon action={action} />
                    <AlertDialogTitle>{text.heading}</AlertDialogTitle>
                    {text.description && <AlertDialogDescription>{text.description}</AlertDialogDescription>}
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel disabled={processing}>{t('actions.cancel')}</AlertDialogCancel>
                    <AlertDialogAction
                        variant={action.color === 'danger' ? 'destructive' : 'default'}
                        disabled={processing}
                        aria-busy={processing || undefined}
                        onClick={run}
                    >
                        {processing && <LoaderCircleIcon className="animate-spin" />}
                        {text.submit}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}

function FormModal(props: ActionModalProps) {
    const { action, options, open, onOpenChange, finalFocus, onClosed } = props;
    const onOpenChangeComplete = (next: boolean) => !next && onClosed();
    const t = useTranslator();
    const text = modalText(action, options, t);
    const icon = <ModalIcon action={action} />;
    if (action.slideOver)
        return (
            <Sheet open={open} onOpenChange={onOpenChange} onOpenChangeComplete={onOpenChangeComplete}>
                <SheetContent className={WIDTHS[action.modalWidth ?? 'md']} finalFocus={finalFocus}>
                    <SheetHeader className="pr-12">
                        {icon}
                        <SheetTitle>{text.heading}</SheetTitle>
                        {text.description && <SheetDescription>{text.description}</SheetDescription>}
                    </SheetHeader>
                    <ActionForm
                        {...props}
                        components={action.schema ?? []}
                        submit={text.submit}
                        className="flex-1 overflow-y-auto px-4"
                        footer={(buttons) => <SheetFooter className="flex-row justify-end">{buttons}</SheetFooter>}
                    />
                </SheetContent>
            </Sheet>
        );
    return (
        <Dialog open={open} onOpenChange={onOpenChange} onOpenChangeComplete={onOpenChangeComplete}>
            <DialogContent className={WIDTHS[action.modalWidth ?? '2xl']} finalFocus={finalFocus}>
                <DialogHeader className="pr-8">
                    {icon}
                    <DialogTitle>{text.heading}</DialogTitle>
                    {text.description && <DialogDescription>{text.description}</DialogDescription>}
                </DialogHeader>
                <ActionForm
                    {...props}
                    components={action.schema ?? []}
                    submit={text.submit}
                    className="max-h-[60vh] overflow-y-auto"
                    footer={(buttons) => <DialogFooter>{buttons}</DialogFooter>}
                />
            </DialogContent>
        </Dialog>
    );
}

type ActionFormProps = ActionModalProps & {
    components: Component[];
    submit: string;
    /** The classes of the fields' container, which scrolls when they are many. */
    className: string;
    footer: (buttons: ReactNode) => ReactNode;
};

/**
 * The modal's fields, on a form store of their own that starts from their defaults each time the modal opens, and
 * that submits their values as the action's input.
 */
function ActionForm(props: ActionFormProps) {
    const { components, url, resourceUrl, slug, options, onOpenChange, submit, className, footer } = props;
    const t = useTranslator();
    const store = useFormStore(components, 'create');
    return (
        <form
            className="contents"
            onSubmit={(event) => {
                event.preventDefault();
                store.submit(
                    'post',
                    url,
                    {
                        ...(options.only && { only: options.only }),
                        preserveScroll: true,
                        invalidateCacheTags: resourceCacheTag(slug),
                        onSuccess: (page) => !failed(page) && succeeded(props),
                    },
                    (input) => body(options.selection, input),
                );
            }}
        >
            <FieldGroup className={className}>
                <FormRenderer store={store} resourceUrl={resourceUrl} columns={{}} />
            </FieldGroup>
            {footer(
                <>
                    <Button
                        type="button"
                        variant="outline"
                        disabled={store.processing}
                        onClick={() => onOpenChange(false)}
                    >
                        {t('actions.cancel')}
                    </Button>
                    <Button type="submit" disabled={store.processing} aria-busy={store.processing || undefined}>
                        {store.processing && <LoaderCircleIcon className="animate-spin" />}
                        {submit}
                    </Button>
                </>,
            )}
        </form>
    );
}

/** The icon beside the modal's heading: the action's, or a warning sign for a confirmation. */
function ModalIcon({ action }: { action: Action }) {
    if (!action.modalIcon && !action.requiresConfirmation) return null;
    return (
        <span className="inline-flex size-10 items-center justify-center rounded-full bg-muted" aria-hidden>
            {action.modalIcon ? (
                <Icon name={action.modalIcon} className="size-5" />
            ) : (
                <TriangleExclamationPointIcon className="size-5" />
            )}
        </span>
    );
}

/** Closes the modal once its action has run, and runs what follows the run. */
function succeeded({ options, onOpenChange }: ActionModalProps) {
    onOpenChange(false);
    options.onSuccess?.();
}

/**
 * The modal's heading, description and submit label, with their defaults: the page's wording, then the action's, then
 * its label and the panel's. A built-in action submits with its own label, such as "Delete".
 */
function modalText(action: Action, options: RunOptions, t: Translator) {
    const label = actionLabel(action, t, options.selection !== undefined);
    return {
        heading: options.heading ?? action.modalHeading ?? label,
        description:
            options.description ??
            action.modalDescription ??
            (action.requiresConfirmation ? t('actions.modal.confirmation') : undefined),
        submit:
            action.modalSubmitActionLabel ??
            (builtinName(action) ? actionLabel(action, t) : undefined) ??
            t(action.requiresConfirmation ? 'actions.confirm' : 'actions.submit'),
    };
}
