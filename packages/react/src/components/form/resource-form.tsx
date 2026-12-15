import {
    formDraftKey,
    failed,
    isBuiltin,
    isLayout,
    MAX_WIDTHS,
    recordKey,
    recordUrl,
    rememberDraft,
    resourceCacheTag,
    restoreDraft,
    type ActionsEndpoint,
    type Component,
    type FileUrls,
    type Form,
    type FormEndpoint,
    type LiveEndpoint,
    type OptionLabels,
    type RecordActionState,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { Link, usePage } from '@inertiajs/react';
import { useEffect, useEffectEvent, useMemo, useRef, useState } from 'react';
import { ConflictDialog } from '@/components/form/conflict-dialog';
import { controlSurface } from '@/components/fields/control-state';
import { FormActionsBar, type AutosaveStatus } from '@/components/form/form-actions-bar';
import { FormRenderer } from '@/components/form/form-renderer';
import { Banner } from '@/components/patterns/banner';
import { WizardActions } from '@/components/layouts/wizard';
import { LiveFieldsContext, RecordPresence, type LiveFields } from '@/components/presence-avatars';
import { RecordChangedBanner } from '@/components/record-changed-banner';
import { RenderHook } from '@/components/render-hook';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/ui/button';
import { fieldOf, useFieldFocus } from '@/hooks/use-field-focus';
import { useFormStore } from '@/hooks/use-form-store';
import { useKeyBindings } from '@/hooks/use-key-bindings';
import { useLiveRecord } from '@/hooks/use-live-record';
import { useUnsavedChanges } from '@/hooks/use-unsaved-changes';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

type Props = {
    resource: Resource;
    record?: ResourceRecord;
    optionLabels?: OptionLabels;
    fileUrls?: FileUrls;
    /** The URLs that the record's entries link to, by name. */
    entryUrls?: Record<string, string>;
    /** What each of the form's actions that run on the server is for the user, by name. */
    formActions?: Record<string, RecordActionState>;
};

/** The name of the submit button that creates the record and returns to a blank create form. */
const ANOTHER = 'another';

/**
 * The create form, or with a `record`, the edit form, which submits the form store's values as JSON, once its file
 * fields have uploaded their files. An edit that another save overtook asks which values to keep where both changed a
 * field, in a dialog that opens in the top layer from inside the form and holds no form of its own. A form with a wizard
 * shows its buttons in the wizard, and its submit buttons on the last step only. Any other keeps them in the sticky
 * action bar at the bottom of the window, unless its resource opts out, and ⌘S or Ctrl+S saves it. A locked form, whose
 * record the server refuses to save, shows no save button, binds no shortcut, never autosaves and validates nothing, so
 * that its wizard moves between steps freely.
 *
 * The edit form of a resource that autosaves saves on its own once the user has stopped changing it for the resource's
 * delay, as one save of every change since the last, version-guarded as a save is and quiet unless it fails: the bar
 * says whether it is saving, saved or not saved, and a save that another overtook opens the conflict dialog. A failed
 * autosave waits for the user's next change before it tries again. A collaborative field's edits, the user's and the
 * others', start no autosave: its shared draft keeps them, and only a save publishes them.
 *
 * The form remembers its unsaved values, its secrets aside, in the page's entry in the browser's history
 * (`rememberDraft`), so that coming back to the page through the history restores them, under a bar that offers to
 * discard them. A save forgets them unless it fails, and so does a change of the record's version. A save that the
 * network fails keeps the form, says that nothing was saved with a Retry button, and goes again once when the browser
 * is back online, which the record's version keeps from overwriting a later save.
 *
 * On an edit page whose `presence` channel the panel gives, as a panel that broadcasts does, the form is live (D55): it
 * shows the others who have the record open, at its top and on the field each of them is in, and tells them the field
 * its user is in, never its value. A save that another user makes reloads the record alone, whose changes go into the
 * fields the user left alone; a field that both changed keeps the user's value, with who saved theirs, and a banner
 * offers the choice of the values to keep. A banner also tells the user that another deleted the record.
 */
export function ResourceForm(props: Props) {
    // Discarding a draft starts the form over, from the record's values.
    const [restarts, setRestarts] = useState(0);
    return <DraftedForm key={restarts} {...props} onDiscard={() => setRestarts((count) => count + 1)} />;
}

function DraftedForm({
    resource,
    record,
    optionLabels,
    fileUrls,
    entryUrls,
    formActions = {},
    onDiscard,
}: Props & { onDiscard: () => void }) {
    const page = usePage();
    const { panel } = page.props;
    const t = useTranslator();
    const base = `${panel.path}/${resource.slug}`;
    const invalidateCacheTags = resourceCacheTag(resource.slug);
    const endpoint: FormEndpoint = record
        ? {
              method: 'patch',
              url: recordUrl(base, resource, record),
              options: { invalidateCacheTags },
          }
        : { method: 'post', url: base };
    const live: LiveEndpoint = record
        ? {
              url: `${base}/form-state`,
              action: 'update',
              key: recordKey(resource, record),
          }
        : { url: `${base}/form-state`, action: 'create' };
    const actions: ActionsEndpoint = {
        ...live,
        url: `${base}/form-actions`,
        states: formActions,
    };
    const key = formDraftKey(resource.slug, record && recordKey(resource, record));
    const [draft] = useState(() => restoreDraft(key, record?.version));
    const locked = !!resource.form.locked;
    // A locked record takes no save, so its form validates nothing either, and its wizard moves freely between steps.
    const store = useFormStore({
        components: resource.form.components,
        operation: record ? 'edit' : 'create',
        record,
        endpoint: locked ? undefined : endpoint,
        live,
        actions,
        draft,
    });
    useUnsavedChanges(store.isDirty);
    const channel = record ? (page.props as { presence?: string | null }).presence : undefined;
    const presence = useFieldFocus(panel.broadcasting, channel, store.fields);
    const change = useLiveRecord(store, resource.slug, presence);
    const [reviewing, setReviewing] = useState(false);
    const names = useMemo(() => new Set(store.fields.map(({ name }) => name)), [store.fields]);
    const liveFields: LiveFields | null = channel
        ? {
              focusedOn: presence.focusedOn,
              conflictOf: (id) =>
                  store.recordConflicts.some(({ field }) => field.name === id) ? { by: change?.by } : undefined,
              review: () => setReviewing(true),
              record: { url: endpoint.url, presence: channel },
          }
        : null;
    const [offline, setOffline] = useState(false);
    const form = useRef<HTMLFormElement>(null);
    // The button that sent the last save, which a retry presses again.
    const [submitter, setSubmitter] = useState<HTMLElement | null>(null);
    const save = useRef<HTMLButtonElement>(null);
    const wizard = hasWizard(resource.form.components);
    const [autosave, setAutosave] = useState<AutosaveStatus | null>(null);

    // A running save forgets the draft, and one that fails, which leaves the form dirty, remembers it again. A visit
    // that stays on the page, such as the sidebar's badges or a tab written to the URL, writes the remembered state it
    // read before it landed, which may hold a draft since saved or discarded, so after each new page the draft is
    // remembered again, or forgotten again.
    const unsaved = store.isDirty && !store.processing;
    useEffect(() => {
        if (!unsaved && !restoreDraft(key, record?.version)) return;
        rememberDraft(key, store.fields, unsaved ? store.values : null, record?.version);
    }, [unsaved, store.fields, store.values, key, record?.version, page]);

    const delay = record && !locked ? (resource.autosave ?? undefined) : undefined;
    // The fields whose value is a shared document's, as a collaborative editor's is in a live form of a panel that
    // broadcasts, and the changes of the others, which each start the autosave's delay again.
    const shared = useMemo(
        () =>
            new Set(
                channel && panel.broadcasting
                    ? store.fields.flatMap((field) =>
                          isBuiltin(field) && field.component === 'RichEditor' && field.collaborative
                              ? [field.name]
                              : [],
                      )
                    : [],
            ),
        [channel, panel.broadcasting, store.fields],
    );
    const [changes, setChanges] = useState(0);
    const seen = useRef(store.values);
    useEffect(() => {
        const before = seen.current;
        seen.current = store.values;
        const names = new Set([...Object.keys(before), ...Object.keys(store.values)]);
        if ([...names].some((name) => !shared.has(name) && before[name] !== store.values[name])) {
            setChanges((count) => count + 1);
        }
    }, [store.values, shared]);
    // Reads the store as it is when the delay ends, rather than when the change that started it was made.
    const saveOnItsOwn = useEffectEvent(() => {
        if (!store.autosave || !store.isDirty || store.processing || store.uploading) return;
        if (store.conflicts.length > 0) return;
        setAutosave('saving');
        store.autosave((saved) => setAutosave(saved ? 'saved' : 'failed'));
    });
    // Only a change on the page starts the delay: neither the form as it opens, a draft that it restored among them,
    // nor a shared document's edits, which would otherwise reach the record once the delay since the form opened ends.
    useEffect(() => {
        if (delay === undefined || changes === 0) return;
        const timer = setTimeout(() => saveOnItsOwn(), delay);
        return () => clearTimeout(timer);
    }, [delay, changes]);

    useKeyBindings(
        wizard || locked
            ? []
            : [
                  {
                      id: 'halogen:save',
                      label: t(record ? 'resources.form.save' : 'resources.form.create'),
                      keys: 'mod+s',
                      isEnabled: () => !store.processing && !store.uploading,
                      run: () => form.current?.requestSubmit(save.current),
                  },
              ],
    );

    const retry = () => form.current?.requestSubmit(submitter);
    const onOnline = useEffectEvent(retry);
    useEffect(() => {
        if (!offline) return;
        const again = () => onOnline();
        window.addEventListener('online', again, { once: true });
        return () => window.removeEventListener('online', again);
    }, [offline]);

    // A save that the user sent, rather than the autosave, shows on the button that sent it.
    const sending = store.processing && autosave !== 'saving';
    const another = sending && submitter?.getAttribute('name') === ANOTHER;
    // A wizard may name the save button itself.
    const submit = (label?: string) =>
        !locked && (
            <>
                <SubmitButton ref={save} pending={sending && !another} disabled={store.processing || store.uploading}>
                    {label ?? t(record ? 'resources.form.save' : 'resources.form.create')}
                </SubmitButton>
                {!record && resource.table.createAnother && (
                    <SubmitButton
                        name={ANOTHER}
                        variant="outline"
                        pending={another}
                        disabled={store.processing || store.uploading}
                    >
                        {t('resources.form.create_another')}
                    </SubmitButton>
                )}
            </>
        );
    const cancel = (
        <Button variant="outline" className={cn('h-control', controlSurface)} render={<Link href={base} />}>
            {t('actions.cancel')}
        </Button>
    );

    return (
        // The handlers follow the focus inside the form, and take no key or click.
        // oxlint-disable-next-line jsx-a11y/no-noninteractive-element-interactions
        <form
            ref={form}
            noValidate
            onSubmit={(event) => {
                event.preventDefault();
                if (locked) return;
                const button = (event.nativeEvent as SubmitEvent).submitter;
                setSubmitter(button);
                setOffline(false);
                setAutosave(null);
                // The form keeps its values, unsaved, rather than Inertia's rejecting the visit.
                const onNetworkError = () => {
                    setOffline(true);
                    return false;
                };
                if (record) {
                    store.submit(endpoint.method, endpoint.url, {
                        invalidateCacheTags,
                        onNetworkError,
                    });
                } else if (button?.getAttribute('name') === ANOTHER) {
                    // The server returns to this page, whose form then starts over blank unless the save failed.
                    store.submit('post', `${base}?_another=1`, {
                        invalidateCacheTags,
                        onNetworkError,
                        preserveState: (page) => Object.keys(page.props.errors ?? {}).length > 0 || failed(page),
                    });
                } else {
                    store.submit(endpoint.method, endpoint.url, {
                        invalidateCacheTags,
                        onNetworkError,
                    });
                }
            }}
            onFocus={(event) => {
                if (form.current) presence.focus(fieldOf(event.target, form.current, names));
            }}
            onBlur={(event) => {
                if (!form.current?.contains(event.relatedTarget)) presence.focus(null);
            }}
            className={formWidth(resource.form)}
        >
            <div className="flex flex-col gap-sections">
                <RecordPresence presence={presence} />
                <RecordChangedBanner
                    change={change}
                    conflicts={store.recordConflicts.length}
                    onReview={() => setReviewing(true)}
                />
                {offline && (
                    <Banner
                        tone="danger"
                        actions={
                            <Button
                                type="button"
                                variant="outline"
                                size="sm"
                                className={cn('h-control-sm', controlSurface)}
                                onClick={retry}
                            >
                                {t('network.retry')}
                            </Button>
                        }
                    >
                        {t('resources.form.offline')}
                    </Banner>
                )}
                {draft && store.isDirty && (
                    <Banner
                        actions={
                            <Button
                                type="button"
                                variant="outline"
                                size="sm"
                                className={cn('h-control-sm', controlSurface)}
                                onClick={() => {
                                    rememberDraft(key, store.fields, null, record?.version);
                                    onDiscard();
                                }}
                            >
                                {t('resources.form.discard_draft')}
                            </Button>
                        }
                    >
                        {t('resources.form.draft_restored')}
                    </Banner>
                )}
                <RenderHook hook="formStart" />
                <WizardActions value={{ submit, cancel }}>
                    <LiveFieldsContext value={liveFields}>
                        <FormRenderer
                            store={store}
                            resourceUrl={base}
                            optionLabels={optionLabels}
                            entryUrls={entryUrls}
                            columns={resource.form.columns}
                            recordKey={record ? recordKey(resource, record) : undefined}
                            files={{
                                target: {
                                    resource: resource.slug,
                                    record: record && recordKey(resource, record),
                                },
                                urls: fileUrls,
                            }}
                            tableOfContents={resource.form.tableOfContents}
                            fillsPage
                        />
                    </LiveFieldsContext>
                </WizardActions>
                <RenderHook hook="formEnd" />
                {!wizard && (
                    <FormActionsBar
                        sticky={!!resource.formActionsAreSticky}
                        isDirty={store.isDirty}
                        autosave={autosave}
                    >
                        {submit()}
                        {cancel}
                    </FormActionsBar>
                )}
            </div>
            {store.conflicts.length > 0 && (
                <ConflictDialog
                    conflicts={store.conflicts}
                    onResolve={store.resolveConflicts}
                    onDismiss={store.dismissConflicts}
                />
            )}
            {reviewing && store.recordConflicts.length > 0 && (
                <ConflictDialog
                    conflicts={store.recordConflicts}
                    saves={false}
                    onResolve={(theirs) => {
                        store.resolveRecordConflicts(theirs);
                        setReviewing(false);
                    }}
                    onDismiss={() => setReviewing(false)}
                />
            )}
        </form>
    );
}

/**
 * The width of a page's form: the page's content width, which it shares with the relation managers under it, or the
 * narrower `maxWidth` that the form sets. The form draws no card around its components: its sections are the cards,
 * and the components that no section holds share one.
 */
export function formWidth(form: Form) {
    return cn('w-full min-w-0', form.maxWidth && MAX_WIDTHS[form.maxWidth]);
}

/** Whether a wizard is among `components`, inside layouts or not, which then shows the form's buttons. */
export function hasWizard(components: Component[]): boolean {
    return components.some(
        (component) =>
            isBuiltin(component) &&
            isLayout(component) &&
            (component.component === 'Wizard' || hasWizard(component.children)),
    );
}
