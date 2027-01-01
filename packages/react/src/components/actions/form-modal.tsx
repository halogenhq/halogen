import {
    colorClass,
    failed,
    ifMatch,
    resourceCacheTag,
    shownFields,
    type Action,
    type Component,
    type FormStore,
    type FormValues,
    modalWidth,
    focusFirstEmpty,
    resetFailedParts,
    hasWizard,
} from '@halogenhq/core';
import { actionLabel, modalText, alignmentOf } from '@halogenhq/core/action-items';
import { runBody, filledValues, startingLabels } from '@halogenhq/core/action-run';
import { uploadTarget } from '@halogenhq/core/upload';
import { usePage } from '@inertiajs/react';
import {
    useEffect,
    useEffectEvent,
    useImperativeHandle,
    useMemo,
    useRef,
    useState,
    type ReactNode,
    type Ref,
    type RefObject,
} from 'react';
import { ActionModal, succeeded, type ModalProps } from '@/components/actions/action-modal';
import { DescriptionSkeleton, ModalIcon, optimistically } from '@/components/actions/action-modal-header';
import { FormSkeleton } from '@/components/actions/form-skeleton';
import { DisabledTrigger } from '@/components/actions/action-trigger';
import { ActionIcon } from '@/components/actions/builtin-actions';
import { FormRenderer } from '@/components/form/form-renderer';
import { InfolistRenderer } from '@/components/infolist-renderer';
import { MODAL_FOOTER, WizardActions } from '@/components/layouts/wizard-actions';
import {
    DIALOG_BODY,
    PHONE_FOOTER,
    ResponsiveDialog,
    ResponsiveDialogContent,
    SHEET_BODY,
} from '@/components/patterns/responsive-dialog';
import { Toolbar, type ToolbarItem } from '@/components/patterns/toolbar';
import { RenderHook } from '@/components/render-hook';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/patterns/button';
import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
import { FieldGroup } from '@/components/ui/field';
import { SheetContent } from '@/components/patterns/sheet';
import { Sheet, SheetDescription, SheetFooter, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { HostFormProvider } from '@/hooks/use-form-context';
import { useFormSelector, useFormStore } from '@/hooks/use-form-store';
import { DiscardDialog } from '@/components/actions/discard-dialog';
import { useUnsavedChanges } from '@/hooks/use-unsaved-changes';
import { body } from '@/lib/body';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

// The focus starts on the heading, so that the user reads what the modal is for before its first field, unless a field
// asks for it; a modal without a field to fill confirms as a confirmation does.
export function FormModal(props: ModalProps) {
    const { action, options, loaded, open, onOpenChange, finalFocus, onClosed } = props;
    const t = useTranslator();
    const alerts = !usePage().props.panel.withoutUnsavedChangesAlerts;
    const narrow = useIsBelow('sm');
    const store = useRef<FormStore>(null);
    const [asking, setAsking] = useState(false);
    const text = modalText(action, options, t, loaded.modal);
    const waits = action.recordModal === true && loaded.loading;
    const alignment = alignmentOf(action);
    const heading = useRef<HTMLHeadingElement>(null);
    const submitButton = useRef<HTMLButtonElement>(null);
    const fields = shownFields(action.schema ?? [], 'create');
    const autofocus = fields.find((field) => field.autofocus)?.name;
    const confirms = fields.length === 0 && action.color !== 'danger';
    const initialFocus = () =>
        (autofocus ? document.getElementById(autofocus) : null) ??
        (confirms && !loaded.loading ? submitButton.current : null) ??
        heading.current;
    // A modal that loads the record opens on its heading, and moves on once the record is there, unless the user did. The
    // form that arrives takes the place of the one that waited, with the button that held the focus.
    const waited = useRef(loaded.loading);
    const focusLoaded = () => {
        if (!waited.current) return;
        const { activeElement } = document;
        if (activeElement !== heading.current && activeElement !== document.body) return;
        if (confirms) submitButton.current?.focus();
        else if (!focusFirstEmpty(store.current)) heading.current?.focus();
    };
    const close = (next: boolean) => {
        if (!next && alerts && store.current?.getSnapshot().isDirty) {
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
        // A dialog renders in place, so the page's form would hold a form action's: the body holds it instead.
        ...(options.form && { container: body }),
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
    const content = (className: string, footer: (buttons: ReactNode) => ReactNode, stacks = false) => (
        // Its store starts from what the server answers.
        <ActionForm
            key={loaded.loading ? 'loading' : 'loaded'}
            {...props}
            heading={text.heading}
            submit={text.submit}
            submitButton={submitButton}
            onShown={focusLoaded}
            className={className}
            footer={footer}
            stacks={stacks}
            close={close}
            storeRef={store}
        />
    );

    if (action.slideOver) {
        const rtl = document.documentElement.dir === 'rtl';
        const side = rtl ? 'left' : 'right';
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
                        {text.description ? (
                            <SheetDescription>{text.description}</SheetDescription>
                        ) : (
                            waits && <DescriptionSkeleton />
                        )}
                    </SheetHeader>
                    {content(SHEET_BODY, (buttons) => (
                        <SheetFooter>{buttons}</SheetFooter>
                    ))}
                    {discard}
                </SheetContent>
            </Sheet>
        );
    }
    return (
        <ResponsiveDialog {...root}>
            <ResponsiveDialogContent
                className={cn('@container', modalWidth(action.modalWidth, '2xl'))}
                initialFocus={initialFocus}
                finalFocus={finalFocus}
            >
                <DialogHeader className={cn('pe-8', alignment.header)}>
                    <DialogTitle ref={heading} tabIndex={-1} className="leading-snug outline-none">
                        <ModalIcon action={action} />
                        {text.heading}
                    </DialogTitle>
                    {text.description ? (
                        <DialogDescription>{text.description}</DialogDescription>
                    ) : (
                        waits && <DescriptionSkeleton />
                    )}
                </DialogHeader>
                {content(
                    DIALOG_BODY,
                    (buttons) => (
                        <DialogFooter className={PHONE_FOOTER}>{buttons}</DialogFooter>
                    ),
                    narrow,
                )}
                {discard}
            </ResponsiveDialogContent>
        </ResponsiveDialog>
    );
}

type ActionFormProps = ModalProps & {
    heading: string;
    submit: string;
    submitButton: RefObject<HTMLButtonElement | null>;
    // Runs once the form shows, after the record that the modal loads has arrived.
    onShown: () => void;
    className: string;
    footer: (buttons: ReactNode) => ReactNode;
    // As a bottom sheet's footer wraps them, rather than in one row.
    stacks: boolean;
    close: (open: boolean) => void;
    storeRef: Ref<FormStore>;
};

// `opening` is a key that draws the modal anew where the last one's code didn't load, which left it open.
type Stacked = { action: Action; input: FormValues; trigger: HTMLElement; opening: number };

const NONE: Component[] = [];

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
        heading,
        submit,
        submitButton,
        onShown,
        className,
        footer,
        stacks,
        close,
        storeRef,
    } = props;
    const t = useTranslator();
    const components: Component[] = action.schema ?? NONE;
    const fill = loaded.modal?.fill;
    const record = useMemo(() => (fill ? filledValues(components, fill) : undefined), [components, fill]);
    const optionLabels = useMemo(() => startingLabels(action, loaded.modal), [action, loaded.modal]);
    const store = useFormStore({
        components,
        operation: 'create',
        record,
        // A form action's fields work in the browser alone.
        endpoint: options.form
            ? undefined
            : {
                  method: 'post',
                  url,
                  ...((options.selection || options.input) && {
                      wrap: (input) => runBody(options.selection, { ...input, ...options.input }),
                  }),
              },
        live: { url: `${url}/form-state` },
        runs: action,
        signal: loaded.signal,
    });
    const [stacked, setStacked] = useState<Stacked | null>(null);
    const [stackedOpen, setStackedOpen] = useState(false);
    const { loading } = loaded;
    const content = loaded.modal?.content;
    const processing = useFormSelector(store, (form) => form.processing);
    const busy = useFormSelector(store, (form) => form.processing || form.validating);
    const isDirty = useFormSelector(store, (form) => form.isDirty);
    const target = uploads && uploadTarget(uploads, name, options.key);
    // The page that a form action leads to is no reason to keep what it has just run with.
    useUnsavedChanges(isDirty && !(options.form && processing));
    // The modal asks before it closes by the form as it is then, not as it was last drawn.
    useImperativeHandle(storeRef, () => store, [store]);
    const shown = useEffectEvent(onShown);
    useEffect(() => {
        if (!loading) shown();
    }, [loading]);

    const openFooter = (footerAction: Action, trigger: HTMLElement) => {
        const denial = loaded.modal?.footerActions?.[footerAction.name]?.authorizationNotification;
        if (denial) return void toast({ status: 'danger', title: denial });
        const { fields, submitted: input } = store.getSnapshot();
        const opened = () => {
            resetFailedParts();
            setStacked((last) => ({ action: footerAction, input, trigger, opening: (last?.opening ?? 0) + 1 }));
            setStackedOpen(true);
        };
        if (fields.length === 0) return opened();
        store.validate(
            fields.map(({ name }) => name),
            opened,
        );
    };

    const cancel = (
        <Button type="button" variant="outline" disabled={processing} onClick={() => close(false)}>
            {t('actions.cancel')}
        </Button>
    );
    // A wizard in the modal may name its submit button itself.
    const submitControl = (label = submit) => (
        <SubmitButton
            ref={submitButton}
            className={action.color ? colorClass(action.color, 'solid') : undefined}
            pending={processing}
            disabled={busy || loading}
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
                disabled={busy || loading}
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
    // A wizard draws the footer's buttons itself, in the modal's footer.
    const wizard = hasWizard(components);
    const [wizardFooter, setWizardFooter] = useState<HTMLDivElement | null>(null);
    // The row under a modal without a wizard keeps Cancel longest, then the footer actions, and always the action's own.
    const items: ToolbarItem[] = [
        {
            key: 'cancel',
            control: cancel,
            menuItem: (
                <DropdownMenuItem disabled={processing} onClick={() => close(false)}>
                    {t('actions.cancel')}
                </DropdownMenuItem>
            ),
        },
        ...footerActions.map((footerAction) => ({
            key: footerAction.name,
            control: footerControl(footerAction),
            menuItem: (
                <DropdownMenuItem
                    disabled={busy || loading || disabledReason(footerAction) !== undefined}
                    onClick={(event) => openFooter(footerAction, event.currentTarget)}
                >
                    <ActionIcon action={footerAction} />
                    {actionLabel(footerAction, t)}
                </DropdownMenuItem>
            ),
        })),
    ];
    const primary = submitControl(wizard ? t('forms.wizard.next') : undefined);
    const buttons = stacks ? (
        <>
            {cancel}
            {footerActions.map(footerControl)}
            {primary}
        </>
    ) : (
        <Toolbar items={items} primary={primary} className={cn('w-full', alignmentOf(action).footer)} />
    );

    return (
        <>
            <form
                className="contents"
                noValidate
                onSubmit={(event) => {
                    event.preventDefault();
                    if (options.form) {
                        // React carries the submit through its own tree to the page's form around the action.
                        event.stopPropagation();
                        return options.form.runAction(action, {
                            form: store,
                            signal: loaded.signal,
                            onDone: () => succeeded(props),
                        });
                    }
                    if (loading) return;
                    if (options.optimistic) return optimistically(props, t);
                    store.submit(
                        'post',
                        url,
                        {
                            headers: ifMatch(options.version),
                            ...(options.only && { only: options.only }),
                            preserveScroll: true,
                            invalidateCacheTags: resourceCacheTag(slug),
                            onSuccess: (page) => !failed(page) && succeeded(props),
                        },
                        (input) => runBody(options.selection, { ...input, ...options.input }),
                    );
                }}
            >
                <FieldGroup className={className} aria-busy={loading || undefined}>
                    <HostFormProvider value={store}>
                        <RenderHook hook="actionModalContentBefore" />
                    </HostFormProvider>
                    {loading && (
                        <>
                            <span className="sr-only">{t('actions.modal.loading', { label: heading })}</span>
                            {action.modalContent && (
                                <FormSkeleton
                                    components={action.modalContent.components}
                                    columns={action.modalContent.columns}
                                    operation="view"
                                />
                            )}
                            {components.length > 0 && <FormSkeleton components={components} operation="create" />}
                        </>
                    )}
                    {action.modalContent && content && (
                        <InfolistRenderer
                            infolist={action.modalContent}
                            record={content.values}
                            entryUrls={content.urls}
                        />
                    )}
                    {!loading && (
                        <WizardActions value={{ submit: run, cancel, local: true, footer: wizardFooter }}>
                            <FormRenderer
                                store={store}
                                resourceUrl={resourceUrl}
                                optionsUrl={url}
                                optionLabels={optionLabels}
                                columns={{}}
                                files={target && { target }}
                            />
                        </WizardActions>
                    )}
                    <HostFormProvider value={store}>
                        <RenderHook hook="actionModalContentAfter" />
                    </HostFormProvider>
                </FieldGroup>
                {footer(wizard && !loading ? <div ref={setWizardFooter} className={MODAL_FOOTER} /> : buttons)}
            </form>
            {stacked && (
                <ActionModal
                    key={stacked.opening}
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
