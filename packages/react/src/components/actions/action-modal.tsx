import {
    colorClass,
    failed,
    resourceCacheTag,
    shownFields,
    type Action,
    type Component,
    type FormStoreValues,
    type OptionLabels,
    type Translator,
} from '@halogenhq/core';
import { actionUploadTarget } from '@halogenhq/core/upload';
import { router, usePage } from '@inertiajs/react';
import { cn } from 'cn';
import { LoaderCircleIcon } from 'lucide-react';
import { useEffect, useRef, useState, type ReactNode, type RefObject } from 'react';
import { alignmentOf, ModalIcon, modalText } from '@/components/actions/action-modal-header';
import { body, runOptimistic, runUrl, type RunOptions } from '@/components/actions/action-runner';
import { DisabledTrigger } from '@/components/actions/action-trigger';
import { ActionIcon, actionLabel } from '@/components/actions/builtin-actions';
import { FormRenderer } from '@/components/form-renderer';
import { InfolistRenderer } from '@/components/infolist-renderer';
import { WizardActions } from '@/components/layouts/wizard';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { Toolbar, type ToolbarItem } from '@/components/patterns/toolbar';
import { RenderHook } from '@/components/render-hook';
import { hasWizard } from '@/components/resource-form';
import { PendingLabel, SubmitButton } from '@/components/submit-button';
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
import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
import { FieldGroup } from '@/components/ui/field';
import { SheetContent } from '@/components/patterns/sheet';
import { Sheet, SheetDescription, SheetFooter, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import { type Loaded, useRecordModal } from '@/hooks/use-record-modal';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { useUnsavedChanges } from '@/hooks/use-unsaved-changes';
import { useFormStore } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';
import { modalWidth } from '@/lib/modal-width';
import { toast } from '@/lib/toast';

export type ActionModalProps = {
    action: Action;
    /** The endpoint that runs the action. */
    url: string;
    /** The resource's URL, under which the modal's relationship selects search their options. */
    resourceUrl: string;
    /** The resource's slug, whose cached pages a run invalidates. */
    slug: string;
    /**
     * Who owns the action, the resource `slug` or the schema page `slug`, for whose action the modal's file fields
     * upload (see `actionUploadTarget`). Without it, they upload nothing.
     */
    uploads?: 'resource' | 'page';
    /** A bulk action's selection, the page's wording of the modal, and what follows a run. */
    options: RunOptions;
    open: boolean;
    onOpenChange: (open: boolean) => void;
    /**
     * Where the focus returns when the modal closes: the trigger, or the menu's when a menu item opened it, or `null`
     * for UI SDK's own return when neither is left.
     */
    finalFocus: () => HTMLElement | null;
    /** Runs once the modal has closed and its animation has ended. */
    onClosed: () => void;
    /** A footer action's: the validated input of the modal that it opened from, which its own modal's fill reads. */
    parentInput?: FormStoreValues;
    /**
     * A footer action's: shows the errors, by field, that the server found in `parentInput` as the modal loaded, in the
     * modal that it opened from, as this one closes.
     */
    onInvalid?: (errors: Record<string, string>) => void;
};

type ModalProps = ActionModalProps & { loaded: Loaded };

/**
 * The modal that an action opens before it runs: a confirmation, or a form of its content, its fields and its footer
 * actions, in a dialog or, with `slideOver`, in a sheet at the side of the page. While the action runs, the modal waits
 * with its button spinning. It closes once the action has run, and stays open when it fails: with the fields' errors,
 * or with the danger toast of an error the action halted with, so that the user may try again.
 *
 * A modal that depends on its record (`hasRecordModal`), with a `fill`, a heading, a description or content of its
 * own, asks the page for them as the partial reload of its `actionModal` prop, which the server authorizes as the
 * run. A refusal shows as a danger toast, and the modal closes, as a footer action's does when the server finds its
 * parent's input invalid, whose errors show in the parent's modal. A modal that a deep link opens (`authorize`) asks the
 * same of any action, and shows only once the page has sent it.
 */
export function ActionModal(props: ActionModalProps) {
    const { action, url, open, options, parentInput, onOpenChange, onInvalid } = props;
    const loads = action.hasRecordModal === true || options.authorize === true;
    const loaded = useRecordModal(
        loads,
        url,
        options.modalFrom,
        open,
        parentInput,
        () => onOpenChange(false),
        onInvalid,
    );
    // A download action's run sends the browser to its file, which it saves while the page stays: the run is done.
    useEffect(() => (open ? router.on('location', () => succeeded(props)) : undefined), [open]);
    const shown = { ...props, open: open && !(options.authorize && loaded.loading), loaded };
    const form = Boolean(action.schema?.length || action.modalContent || action.extraFooterActions?.length);
    return form ? <FormModal {...shown} /> : <ConfirmationModal {...shown} />;
}

/**
 * The modal of an action that only asks to confirm. Without a description of its own it asks whether to go on, as
 * Filament's does, so that the alert dialog always has the message it points at. Its button says what the action does,
 * filled with the action's color, solid red for a danger action. The focus starts on the button, or on the heading for
 * a danger action, so that Enter never deletes what the user hasn't read about yet.
 */
function ConfirmationModal(props: ModalProps) {
    const { action, url, slug, options, loaded, open, onOpenChange, finalFocus, onClosed } = props;
    const t = useTranslator();
    const [processing, setProcessing] = useState(false);
    const heading = useRef<HTMLHeadingElement>(null);
    const submit = useRef<HTMLButtonElement>(null);
    const text = modalText(action, options, t, loaded.modal);
    const alignment = alignmentOf(action);
    const danger = action.color === 'danger';
    const run = () =>
        options.optimistic
            ? optimistically(props, t)
            : router.post(runUrl(url, options.version), body(options.selection, options.input ?? {}), {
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
            <AlertDialogContent
                data-halogen-modal=""
                className={modalWidth(action.modalWidth, 'md')}
                initialFocus={() => (danger ? heading.current : submit.current)}
                finalFocus={finalFocus}
            >
                {/* The header's grid would stretch its two columns over a wider dialog, parting the icon from its text. */}
                <AlertDialogHeader
                    className={cn('sm:has-data-[slot=alert-dialog-media]:justify-start', alignment.header)}
                >
                    <ModalIcon action={action} media />
                    <AlertDialogTitle ref={heading} tabIndex={-1} className="outline-none">
                        {text.heading}
                    </AlertDialogTitle>
                    <AlertDialogDescription>
                        {text.description ?? t('actions.modal.confirmation')}
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter className={alignment.footer}>
                    <AlertDialogCancel disabled={processing}>{t('actions.cancel')}</AlertDialogCancel>
                    <AlertDialogAction
                        ref={submit}
                        className={action.color ? colorClass(action.color, 'solid') : undefined}
                        disabled={processing || loaded.loading}
                        aria-busy={processing || loaded.loading || undefined}
                        onClick={run}
                    >
                        <PendingLabel pending={processing || loaded.loading}>{text.submit}</PendingLabel>
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}

/**
 * The modal of an action with content, fields or footer actions: a dialog centred in the window from `sm` up and a
 * bottom sheet below it, or a slide-over. Its header and its buttons stay in view as its body scrolls in a slide-over,
 * and in a dialog with `stickyModalHeader` or `stickyModalFooter`; any other dialog scrolls as a whole. Its buttons
 * follow every dialog's footer: Cancel first and the action's own last, in one row whose footer actions move into its
 * "More" menu when it has no room for them, and stacked under a bottom sheet with the action's own on top. Closing it
 * once the user has changed a field asks first, when the panel alerts on unsaved changes, and
 * `withoutClosingByClickingAway` keeps a click outside it from closing it at all.
 *
 * The focus starts on the heading, so that the user reads what the modal is for before its first field, unless a field
 * asks for it with `autofocus`. A modal without a field to fill, such as one that shows the record to approve, asks to
 * confirm as a confirmation does, with the focus on its button, unless the action is a danger one.
 */
function FormModal(props: ModalProps) {
    const { action, options, loaded, open, onOpenChange, finalFocus, onClosed } = props;
    const t = useTranslator();
    const alerts = usePage().props.panel.unsavedChangesAlerts ?? false;
    const narrow = useIsBelow('sm');
    const dirty = useRef(false);
    const [asking, setAsking] = useState(false);
    const text = modalText(action, options, t, loaded.modal);
    const alignment = alignmentOf(action);
    const heading = useRef<HTMLHeadingElement>(null);
    const submitButton = useRef<HTMLButtonElement>(null);
    const fields = shownFields(action.schema ?? [], 'create');
    const autofocus = fields.find((field) => field.autofocus)?.name;
    const confirms = fields.length === 0 && action.color !== 'danger';
    const initialFocus = () =>
        (autofocus ? document.getElementById(autofocus) : null) ??
        (confirms ? submitButton.current : null) ??
        heading.current;
    // A modal that loads the record opens on its heading, and moves to its button once the button shows.
    const focusLoaded = () => {
        if (confirms && document.activeElement === heading.current) submitButton.current?.focus();
    };
    const close = (next: boolean) => {
        if (!next && alerts && dirty.current) {
            setAsking(true);
        } else {
            onOpenChange(next);
        }
    };
    const root = {
        open,
        onOpenChange: close,
        onOpenChangeComplete: (next: boolean) => !next && onClosed(),
        closeOnOutsidePress: action.withoutClosingByClickingAway !== true,
    };
    const icon = <ModalIcon action={action} />;
    const discard = (
        <DiscardDialog
            open={asking}
            onKeep={() => setAsking(false)}
            onDiscard={() => {
                setAsking(false);
                onOpenChange(false);
            }}
        />
    );
    const content = (className: string, footer: (buttons: ReactNode) => ReactNode, stacks = false) =>
        loaded.loading ? (
            <div className="flex justify-center py-6" aria-busy>
                <LoaderCircleIcon className="animate-spin text-muted-foreground" />
                <span className="sr-only">{t('actions.modal.loading', { label: text.heading })}</span>
            </div>
        ) : (
            <ActionForm
                {...props}
                submit={text.submit}
                submitButton={submitButton}
                onShown={focusLoaded}
                className={className}
                footer={footer}
                stacks={stacks}
                close={close}
                dirty={dirty}
            />
        );

    if (action.slideOver) {
        const rtl = document.documentElement.dir === 'rtl';
        const side = (action.slideOverPosition === 'start') !== rtl ? 'left' : 'right';
        return (
            <Sheet {...root}>
                <SheetContent
                    side={side}
                    className={cn('@container', modalWidth(action.modalWidth, 'md'))}
                    initialFocus={initialFocus}
                    finalFocus={finalFocus}
                >
                    <SheetHeader className={cn('pe-12', alignment.header)}>
                        {icon}
                        <SheetTitle ref={heading} tabIndex={-1} className="outline-none">
                            {text.heading}
                        </SheetTitle>
                        {text.description && <SheetDescription>{text.description}</SheetDescription>}
                    </SheetHeader>
                    {content('flex-1 overflow-y-auto px-4', (buttons) => (
                        <SheetFooter>{buttons}</SheetFooter>
                    ))}
                    {discard}
                </SheetContent>
            </Sheet>
        );
    }
    const sticky = action.stickyModalHeader || action.stickyModalFooter;
    return (
        <ResponsiveDialog {...root}>
            <ResponsiveDialogContent
                className={cn('@container', modalWidth(action.modalWidth, '2xl'))}
                initialFocus={initialFocus}
                finalFocus={finalFocus}
            >
                <DialogHeader className={cn('pe-8', alignment.header)}>
                    {icon}
                    <DialogTitle ref={heading} tabIndex={-1} className="outline-none">
                        {text.heading}
                    </DialogTitle>
                    {text.description && <DialogDescription>{text.description}</DialogDescription>}
                </DialogHeader>
                {content(
                    sticky ? 'min-h-0 flex-1 overflow-y-auto' : '',
                    (buttons) => (
                        <DialogFooter>{buttons}</DialogFooter>
                    ),
                    narrow,
                )}
                {discard}
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}

/** Asks whether to close a modal whose fields the user changed, which loses the changes. */
function DiscardDialog({ open, onKeep, onDiscard }: { open: boolean; onKeep: () => void; onDiscard: () => void }) {
    const t = useTranslator();
    return (
        <AlertDialog open={open} onOpenChange={(next) => !next && onKeep()}>
            <AlertDialogContent data-halogen-modal="">
                <AlertDialogHeader>
                    <AlertDialogTitle>{t('actions.modal.unsaved.heading')}</AlertDialogTitle>
                    <AlertDialogDescription>{t('actions.modal.unsaved.description')}</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>{t('actions.modal.unsaved.keep')}</AlertDialogCancel>
                    <AlertDialogAction variant="destructive" onClick={onDiscard}>
                        {t('actions.modal.unsaved.discard')}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}

type ActionFormProps = ModalProps & {
    submit: string;
    submitButton: RefObject<HTMLButtonElement | null>;
    /** Runs once the form shows, after the record that the modal loads has arrived. */
    onShown: () => void;
    /** The classes of the body's container, which scrolls when the header and the buttons stay in view. */
    className: string;
    /** Places the modal's buttons in the modal's footer. */
    footer: (buttons: ReactNode) => ReactNode;
    /** Whether the buttons stack, as a bottom sheet's footer stacks them, rather than share one row. */
    stacks: boolean;
    /** Closes the modal, asking first when the user changed a field. */
    close: (open: boolean) => void;
    /** Whether the user changed a field, which the modal reads as it closes. */
    dirty: RefObject<boolean>;
};

/** A footer action that the user opened, over the modal, with its parent's input and the button that opened it. */
type Stacked = { action: Action; input: FormStoreValues; trigger: HTMLElement };

/**
 * The modal's content and fields, on a form store of their own that starts from their fill or defaults each time the
 * modal opens, and that submits their values as the action's input, and whose live fields send its state under the
 * action's endpoint. A wizard's steps, and a footer action before its modal opens, validate the input on the server
 * first (Precognition), which runs nothing.
 *
 * A footer action opens its modal over this one, starting from this modal's validated input, and runs in its place: once
 * it has run, both close.
 */
function ActionForm(props: ActionFormProps) {
    const {
        action,
        url,
        resourceUrl,
        slug,
        uploads,
        options,
        loaded,
        onOpenChange,
        submit,
        submitButton,
        onShown,
        className,
        footer,
        stacks,
        close,
        dirty,
    } = props;
    const t = useTranslator();
    const components: Component[] = action.schema ?? [];
    const fill = loaded.modal?.fill;
    const store = useFormStore(
        components,
        'create',
        fill ? filled(components, fill) : undefined,
        {
            method: 'post',
            url,
            ...((options.selection || options.input) && {
                wrap: (input) => body(options.selection, { ...input, ...options.input }),
            }),
        },
        { url: `${url}/form-state` },
    );
    const [stacked, setStacked] = useState<Stacked | null>(null);
    const [stackedOpen, setStackedOpen] = useState(false);
    const content = loaded.modal?.content;
    const busy = store.processing || store.validating;
    const target = uploads && actionUploadTarget(uploads, slug, resourceUrl, url);
    useUnsavedChanges(store.isDirty);
    useEffect(() => {
        dirty.current = store.isDirty;
    }, [store.isDirty]);
    useEffect(onShown, []);

    const openFooter = (footerAction: Action, trigger: HTMLElement) => {
        const denial = loaded.modal?.footerActions?.[footerAction.name]?.authorizationNotification;
        if (denial) return void toast({ status: 'danger', title: denial });
        const input = store.submitted;
        const opened = () => {
            setStacked({ action: footerAction, input, trigger });
            setStackedOpen(true);
        };
        const names = store.fields.map(({ name }) => name);
        if (store.validate && names.length > 0) {
            store.validate(names, opened);
        } else {
            opened();
        }
    };

    const cancel = (
        <Button type="button" variant="outline" disabled={store.processing} onClick={() => close(false)}>
            {t('actions.cancel')}
        </Button>
    );
    // A wizard in the modal may name its submit button itself.
    const submitControl = (label = submit) => (
        <SubmitButton
            ref={submitButton}
            className={action.color ? colorClass(action.color, 'solid') : undefined}
            pending={store.processing}
            disabled={busy}
        >
            {label}
        </SubmitButton>
    );
    // A record's modal says what each footer action is on the record: one without a state is hidden, a disabled one tells
    // why, and a denied one toasts its denial. Any other modal shows them all, and the server authorizes each run.
    const footerStates = loaded.modal?.footerActions;
    const footerActions = (action.extraFooterActions ?? []).filter(
        (footerAction) => !footerStates || footerStates[footerAction.name],
    );
    const disabledReason = (footerAction: Action) => {
        const state = footerStates?.[footerAction.name];
        return state?.disabled ? (state.tooltip ?? footerAction.tooltip ?? '') : undefined;
    };
    const footerControl = (footerAction: Action) => {
        const content = (
            <>
                <ActionIcon action={footerAction} />
                {actionLabel(footerAction, t)}
            </>
        );
        const reason = disabledReason(footerAction);
        if (reason !== undefined) {
            return (
                <DisabledTrigger
                    key={footerAction.name}
                    button={{ type: 'button', variant: 'outline' }}
                    content={content}
                    reason={reason}
                />
            );
        }
        return (
            <Button
                key={footerAction.name}
                type="button"
                variant="outline"
                disabled={busy || loaded.loading}
                onClick={(event) => openFooter(footerAction, event.currentTarget)}
            >
                {content}
            </Button>
        );
    };
    const run = (label?: string) => (
        <>
            {footerActions.map(footerControl)}
            {submitControl(label)}
        </>
    );
    const wizard = hasWizard(components);
    // The row under a modal without a wizard keeps Cancel longest, then the footer actions, and always the action's own.
    const items: ToolbarItem[] = [
        {
            key: 'cancel',
            control: cancel,
            menuItem: (
                <DropdownMenuItem disabled={store.processing} onClick={() => close(false)}>
                    {t('actions.cancel')}
                </DropdownMenuItem>
            ),
        },
        ...footerActions.map((footerAction) => ({
            key: footerAction.name,
            control: footerControl(footerAction),
            menuItem: (
                <DropdownMenuItem
                    disabled={busy || loaded.loading || disabledReason(footerAction) !== undefined}
                    onClick={(event) => openFooter(footerAction, event.currentTarget)}
                >
                    <ActionIcon action={footerAction} />
                    {actionLabel(footerAction, t)}
                </DropdownMenuItem>
            ),
        })),
    ];
    // A bottom sheet's footer runs its column in reverse, so the action's own button stacks on top.
    const buttons = stacks ? (
        <>
            {cancel}
            {run()}
        </>
    ) : (
        <Toolbar items={items} primary={submitControl()} className={cn('w-full', alignmentOf(action).footer)} />
    );

    return (
        <>
            <form
                className="contents"
                noValidate
                onSubmit={(event) => {
                    event.preventDefault();
                    if (options.optimistic) return optimistically(props, t);
                    store.submit(
                        'post',
                        runUrl(url, options.version),
                        {
                            ...(options.only && { only: options.only }),
                            preserveScroll: true,
                            invalidateCacheTags: resourceCacheTag(slug),
                            onSuccess: (page) => !failed(page) && succeeded(props),
                        },
                        (input) => body(options.selection, { ...input, ...options.input }),
                    );
                }}
            >
                <FieldGroup className={className}>
                    <RenderHook hook="actionModalContentBefore" />
                    {action.modalContent && content && (
                        <InfolistRenderer
                            infolist={action.modalContent}
                            record={content.values}
                            entryUrls={content.urls}
                        />
                    )}
                    <WizardActions value={{ submit: run, cancel, local: true }}>
                        <FormRenderer
                            store={store}
                            resourceUrl={resourceUrl}
                            optionLabels={loaded.modal?.optionLabels as OptionLabels | undefined}
                            columns={{}}
                            files={target && { target }}
                        />
                    </WizardActions>
                    <RenderHook hook="actionModalContentAfter" />
                </FieldGroup>
                {!wizard && footer(buttons)}
            </form>
            {stacked && (
                <ActionModal
                    action={stacked.action}
                    url={`${url}.${encodeURIComponent(stacked.action.name)}`}
                    resourceUrl={resourceUrl}
                    slug={slug}
                    uploads={uploads}
                    options={{
                        only: options.only,
                        modalFrom: options.modalFrom,
                        onSuccess: () => {
                            onOpenChange(false);
                            options.onSuccess?.();
                        },
                    }}
                    parentInput={stacked.input}
                    onInvalid={store.setErrors}
                    open={stackedOpen}
                    onOpenChange={setStackedOpen}
                    finalFocus={() => (stacked.trigger.isConnected ? stacked.trigger : null)}
                    onClosed={() => setStacked(null)}
                />
            )}
        </>
    );
}

/** The values that the modal's fields start from: the fill's, and the defaults of the fields that it leaves out. */
function filled(components: Component[], fill: Record<string, unknown>): Record<string, unknown> {
    return Object.fromEntries(
        shownFields(components, 'create').map((field) => [
            field.name,
            field.name in fill ? fill[field.name] : field.default,
        ]),
    );
}

/**
 * Runs an optimistic action, which has no input, and closes its modal as the run starts, since the page shows the
 * outcome at once (see `runOptimistic`).
 */
function optimistically({ url, slug, options, onOpenChange }: ActionModalProps, t: Translator) {
    onOpenChange(false);
    runOptimistic(url, slug, options, t);
}

/** Closes the modal once its action has run, and runs what follows the run. */
function succeeded({ options, onOpenChange }: ActionModalProps) {
    onOpenChange(false);
    options.onSuccess?.();
}
