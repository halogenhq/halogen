import {
    colorClass,
    failed,
    resourceCacheTag,
    shownFields,
    type Action,
    type Component,
    type FormValues,
    type OptionLabels,
    type Translator,
    type UploadTarget,
} from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { LoaderCircleIcon } from 'lucide-react';
import { useEffect, useEffectEvent, useMemo, useRef, useState, type ReactNode, type RefObject } from 'react';
import { alignmentOf, ModalIcon, modalText } from '@/components/actions/action-modal-header';
import {
    body,
    runAction,
    runOptimistic,
    runUrl,
    type RunOptions,
    type UploadOwner,
} from '@/components/actions/action-runner';
import { DisabledTrigger } from '@/components/actions/action-trigger';
import { ActionIcon, actionLabel } from '@/components/actions/builtin-actions';
import { controlSurface } from '@/components/fields/control-state';
import { FormRenderer } from '@/components/form/form-renderer';
import { InfolistRenderer } from '@/components/infolist-renderer';
import { WizardActions } from '@/components/layouts/wizard';
import {
    DIALOG_BODY,
    ResponsiveDialog,
    ResponsiveDialogContent,
    SHEET_BODY,
} from '@/components/patterns/responsive-dialog';
import { Toolbar, type ToolbarItem } from '@/components/patterns/toolbar';
import { RenderHook } from '@/components/render-hook';
import { hasWizard } from '@/components/form/resource-form';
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
import { useFormStore } from '@/hooks/use-form-store';
import { useUnsavedChanges } from '@/hooks/use-unsaved-changes';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { modalWidth } from '@/lib/modal-width';
import { toast } from '@/lib/toast';

export type ActionModalProps = {
    action: Action;
    url: string;
    // The action's name, as the modal reads its record and uploads under it: a footer action's after its parent's.
    name: string;
    // The resource's URL, or a relation manager's, under which the modal reads its record and its relationship selects
    // search their options, unless the run's `optionsUrl` names another.
    resourceUrl: string;
    slug: string;
    // Who owns the action, for whose action the modal's file fields upload; without it they upload nothing.
    uploads?: UploadOwner;
    options: RunOptions;
    open: boolean;
    onOpenChange: (open: boolean) => void;
    // `null` leaves the return to UI SDK when neither the trigger nor its menu is left.
    finalFocus: () => HTMLElement | null;
    onClosed: () => void;
    // A footer action's: the validated input of the modal that it opened from, which its own modal's fill reads.
    parentInput?: FormValues;
    // A footer action's: shows the server's errors in `parentInput` in the modal that it opened from.
    onInvalid?: (errors: Record<string, string>) => void;
};

type ModalProps = ActionModalProps & { loaded: Loaded };

// A modal that depends on its record, or that a deep link opens, reads its record from the `action-modal` endpoint,
// which the server authorizes as the run.
export function ActionModal(props: ActionModalProps) {
    const { action, name, resourceUrl, open, options, parentInput, onOpenChange, onInvalid } = props;
    const loaded = useRecordModal({
        loads: action.recordModal === true || options.authorize === true,
        resourceUrl,
        action: name,
        key: options.key,
        open,
        parentInput,
        onFailed: () => onOpenChange(false),
        onInvalid,
    });
    // A download action's run sends the browser to its file, which it saves while the page stays: the run is done.
    const downloaded = useEffectEvent(() => succeeded(props));
    useEffect(() => (open ? router.on('location', () => downloaded()) : undefined), [open]);
    const shown = { ...props, open: open && !(options.authorize && loaded.loading), loaded };
    const form = Boolean(action.schema?.length || action.modalContent || action.extraFooterActions?.length);
    return form ? <FormModal {...shown} /> : <ConfirmationModal {...shown} />;
}

// The focus starts on the heading of a danger action, so that Enter never deletes what the user hasn't read yet. It
// stays a centred card on a phone, where a form's modal is a sheet: UI SDK's alert dialog never presents as one.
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
            : void runAction(url, slug, { ...options, onSuccess: () => succeeded(props) }, setProcessing);
    return (
        <AlertDialog
            open={open}
            onOpenChange={(next) => !processing && onOpenChange(next)}
            onOpenChangeComplete={(next) => !next && onClosed()}
        >
            <AlertDialogContent
                data-halogen-modal=""
                className={cn('modal', modalWidth(action.modalWidth, 'md'))}
                initialFocus={() => (danger ? heading.current : submit.current)}
                finalFocus={finalFocus}
            >
                <AlertDialogHeader className={alignment.header}>
                    <AlertDialogTitle ref={heading} tabIndex={-1} className="leading-snug outline-none">
                        <ModalIcon action={action} />
                        {text.heading}
                    </AlertDialogTitle>
                    <AlertDialogDescription>
                        {text.description ?? t('actions.modal.confirmation')}
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter className={alignment.footer}>
                    <AlertDialogCancel disabled={processing} className={cn('h-control', controlSurface)}>
                        {t('actions.cancel')}
                    </AlertDialogCancel>
                    <AlertDialogAction
                        ref={submit}
                        className={cn('h-control', colorClass(action.color ?? 'primary', 'solid'))}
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

// The focus starts on the heading, so that the user reads what the modal is for before its first field, unless a field
// asks for it; a modal without a field to fill confirms as a confirmation does.
function FormModal(props: ModalProps) {
    const { action, options, loaded, open, onOpenChange, finalFocus, onClosed } = props;
    const t = useTranslator();
    const alerts = usePage().props.panel.unsavedChangesAlerts ?? false;
    const narrow = useIsBelow('sm');
    const [dirty, setDirty] = useState(false);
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
        if (!next && alerts && dirty) {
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
                onDirtyChange={setDirty}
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
                        <SheetTitle ref={heading} tabIndex={-1} className="leading-snug outline-none">
                            <ModalIcon action={action} />
                            {text.heading}
                        </SheetTitle>
                        {text.description && <SheetDescription>{text.description}</SheetDescription>}
                    </SheetHeader>
                    {content(SHEET_BODY, (buttons) => (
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
                data-body-scrolls={sticky ? '' : undefined}
                initialFocus={initialFocus}
                finalFocus={finalFocus}
            >
                <DialogHeader className={cn('pe-8', alignment.header)}>
                    <DialogTitle ref={heading} tabIndex={-1} className="leading-snug outline-none">
                        <ModalIcon action={action} />
                        {text.heading}
                    </DialogTitle>
                    {text.description && <DialogDescription>{text.description}</DialogDescription>}
                </DialogHeader>
                {content(
                    sticky ? DIALOG_BODY : '',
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

function DiscardDialog({ open, onKeep, onDiscard }: { open: boolean; onKeep: () => void; onDiscard: () => void }) {
    const t = useTranslator();
    return (
        <AlertDialog open={open} onOpenChange={(next) => !next && onKeep()}>
            <AlertDialogContent data-halogen-modal="" className="modal">
                <AlertDialogHeader>
                    <AlertDialogTitle>{t('actions.modal.unsaved.heading')}</AlertDialogTitle>
                    <AlertDialogDescription>{t('actions.modal.unsaved.description')}</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel className={cn('h-control', controlSurface)}>
                        {t('actions.modal.unsaved.keep')}
                    </AlertDialogCancel>
                    <AlertDialogAction variant="destructive" className="h-control" onClick={onDiscard}>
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
    // Runs once the form shows, after the record that the modal loads has arrived.
    onShown: () => void;
    className: string;
    footer: (buttons: ReactNode) => ReactNode;
    // As a bottom sheet's footer stacks them, rather than in one row.
    stacks: boolean;
    close: (open: boolean) => void;
    onDirtyChange: (dirty: boolean) => void;
};

type Stacked = { action: Action; input: FormValues; trigger: HTMLElement };

// A footer action opens its modal over this one from this modal's input, which Precognition validates first, and runs
// in its place: once it has run, both close.
function ActionForm(props: ActionFormProps) {
    const {
        action,
        url,
        name,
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
        onDirtyChange,
    } = props;
    const t = useTranslator();
    const components: Component[] = action.schema ?? [];
    const fill = loaded.modal?.fill;
    const record = useMemo(() => (fill ? filled(action.schema ?? [], fill) : undefined), [action.schema, fill]);
    const store = useFormStore({
        components,
        operation: 'create',
        record,
        endpoint: {
            method: 'post',
            url,
            ...((options.selection || options.input) && {
                wrap: (input) => body(options.selection, { ...input, ...options.input }),
            }),
        },
        live: { url: `${url}/form-state` },
    });
    const [stacked, setStacked] = useState<Stacked | null>(null);
    const [stackedOpen, setStackedOpen] = useState(false);
    const content = loaded.modal?.content;
    const busy = store.processing || store.validating;
    const target = uploads && uploadTarget(uploads, name, options.key);
    useUnsavedChanges(store.isDirty);
    useEffect(() => onDirtyChange(store.isDirty), [store.isDirty, onDirtyChange]);
    const shown = useEffectEvent(onShown);
    useEffect(() => shown(), []);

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
        <Button
            type="button"
            variant="outline"
            className={cn('h-control', controlSurface)}
            disabled={store.processing}
            onClick={() => close(false)}
        >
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
                <ActionIcon action={footerAction} labelled />
                {actionLabel(footerAction, t)}
            </>
        );
        const reason = disabledReason(footerAction);
        if (reason !== undefined) {
            return (
                <DisabledTrigger
                    key={footerAction.name}
                    button={{ type: 'button', size: 'md' }}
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
                className={cn('h-control', controlSurface)}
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
                            resourceUrl={options.optionsUrl ?? resourceUrl}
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
                    name={`${name}.${stacked.action.name}`}
                    resourceUrl={resourceUrl}
                    slug={slug}
                    uploads={uploads}
                    options={{
                        only: options.only,
                        key: options.key,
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

// What the modal's file fields upload for: the action of its owner, on the record that it runs on.
function uploadTarget(owner: UploadOwner, action: string, key: string | undefined): UploadTarget {
    if ('page' in owner) return { page: owner.page, action };
    return { resource: owner.resource, action, ...(key !== undefined && { record: key }) };
}

function filled(components: Component[], fill: Record<string, unknown>): Record<string, unknown> {
    return Object.fromEntries(
        shownFields(components, 'create').map((field) => [
            field.name,
            field.name in fill ? fill[field.name] : field.default,
        ]),
    );
}

// The page shows the outcome at once, so the modal closes as the run starts.
function optimistically({ url, slug, options, onOpenChange }: ActionModalProps, t: Translator) {
    onOpenChange(false);
    runOptimistic(url, slug, options, t);
}

function succeeded({ options, onOpenChange }: ActionModalProps) {
    onOpenChange(false);
    options.onSuccess?.();
}
