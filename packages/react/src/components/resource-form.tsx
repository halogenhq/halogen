import {
    draftKey,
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
    type AnyComponent,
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
import { cn } from 'cn';
import { HistoryIcon, WifiOffIcon } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { ConflictDialog } from '@/components/conflict-dialog';
import { FormActionsBar, type AutosaveStatus } from '@/components/form-actions-bar';
import { FormRenderer } from '@/components/form-renderer';
import { WizardActions } from '@/components/layouts/wizard';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { useKeyBindings } from '@/hooks/use-key-bindings';
import { useUnsavedChanges } from '@/hooks/use-unsaved-changes';
import { useFormStore } from '@/lib/form-store';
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
 * shows its buttons in the wizard, and its submit buttons on the last step only. Any other keeps them in a bar at the bottom of the window,
 * unless its resource opts out, and ⌘S or Ctrl+S saves it. A locked form, whose record the server refuses to save,
 * shows no save button, binds no shortcut, never autosaves and validates nothing, so that its wizard moves between
 * steps freely.
 *
 * The edit form of a resource that autosaves saves on its own once the user has stopped changing it for the resource's
 * delay, as one save of every change since the last, version-guarded as a save is and quiet unless it fails: the bar
 * says whether it is saving, saved or not saved, and a save that another overtook opens the conflict dialog. A failed
 * autosave waits for the user's next change before it tries again.
 *
 * The form remembers its unsaved values, its secrets aside, in the page's entry in the browser's history
 * (`rememberDraft`), so that coming back to the page through the history restores them, under a bar that offers to
 * discard them. A save forgets them unless it fails, and so does a change of the record's version. A save that the
 * network fails keeps the form, says that nothing was saved with a Retry button, and goes again once when the browser
 * is back online, which the record's version keeps from overwriting a later save.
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
        ? { method: 'patch', url: recordUrl(base, resource, record), options: { invalidateCacheTags } }
        : { method: 'post', url: base };
    const live: LiveEndpoint = record
        ? { url: `${base}/form-state`, action: 'update', key: recordKey(resource, record) }
        : { url: `${base}/form-state`, action: 'create' };
    const actions: ActionsEndpoint = { ...live, url: `${base}/form-actions`, states: formActions };
    const key = draftKey(resource.slug, record && recordKey(resource, record));
    const [draft] = useState(() => restoreDraft(key, record?.version));
    const locked = !!resource.form.locked;
    // A locked record takes no save, so its form validates nothing either, and its wizard moves freely between steps.
    const store = useFormStore(
        resource.form.components,
        record ? 'edit' : 'create',
        record,
        locked ? undefined : endpoint,
        live,
        actions,
        draft,
    );
    useUnsavedChanges(store.isDirty);
    const [offline, setOffline] = useState(false);
    const form = useRef<HTMLFormElement>(null);
    // The button that sent the last save, which a retry presses again.
    const submitter = useRef<HTMLElement | null>(null);
    const save = useRef<HTMLButtonElement>(null);
    const wizard = hasWizard(resource.form.components);
    const [autosave, setAutosave] = useState<AutosaveStatus | null>(null);

    // A running save forgets the draft, and one that fails, which leaves the form dirty, remembers it again. A visit
    // that stays on the page, such as the sidebar's badges or a tab written to the URL, writes the remembered state it
    // read before it landed, so the draft is remembered again after each new page.
    const unsaved = store.isDirty && !store.processing;
    const remembered = useRef(!!draft);
    useEffect(() => {
        if (!unsaved && !remembered.current) return;
        remembered.current = unsaved;
        rememberDraft(key, store.fields, unsaved ? store.values : null, record?.version);
    }, [unsaved, store.values, page]);

    // The store as it is when the autosave's delay ends, rather than when the change that started it was made.
    const latest = useRef(store);
    useEffect(() => {
        latest.current = store;
    });
    const delay = record && !locked ? (resource.autosave ?? undefined) : undefined;
    useEffect(() => {
        if (delay === undefined) return;
        const timer = setTimeout(() => {
            const now = latest.current;
            if (!now.autosave || !now.isDirty || now.processing || now.uploading || now.conflicts.length > 0) return;
            setAutosave('saving');
            now.autosave((saved) => setAutosave(saved ? 'saved' : 'failed'));
        }, delay);
        return () => clearTimeout(timer);
    }, [delay, store.values]);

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

    const retry = () => form.current?.requestSubmit(submitter.current);
    useEffect(() => {
        if (!offline) return;
        window.addEventListener('online', retry, { once: true });
        return () => window.removeEventListener('online', retry);
    }, [offline]);

    // A save that the user sent, rather than the autosave, shows on the button that sent it.
    const sending = store.processing && autosave !== 'saving';
    const another = sending && submitter.current?.getAttribute('name') === ANOTHER;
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
        <Button variant="outline" render={<Link href={base} />}>
            {t('actions.cancel')}
        </Button>
    );

    return (
        <form
            ref={form}
            noValidate
            onSubmit={(event) => {
                event.preventDefault();
                if (locked) return;
                submitter.current = (event.nativeEvent as SubmitEvent).submitter;
                setOffline(false);
                setAutosave(null);
                // The form keeps its values, unsaved, rather than Inertia's rejecting the visit.
                const onNetworkError = () => {
                    setOffline(true);
                    return false;
                };
                if (record) {
                    store.submit(endpoint.method, endpoint.url, { invalidateCacheTags, onNetworkError });
                } else if (submitter.current?.getAttribute('name') === ANOTHER) {
                    // The server returns to this page, whose form then starts over blank unless the save failed.
                    store.submit('post', `${base}?_another=1`, {
                        invalidateCacheTags,
                        onNetworkError,
                        preserveState: (page) => Object.keys(page.props.errors ?? {}).length > 0 || failed(page),
                    });
                } else {
                    store.submit(endpoint.method, endpoint.url, { invalidateCacheTags, onNetworkError });
                }
            }}
            className={formWidth(resource.form)}
        >
            <FieldGroup>
                {offline && (
                    <div
                        role="alert"
                        className="flex items-center gap-2 rounded-lg border border-danger/30 bg-danger-subtle px-3 py-2 text-sm text-danger-text"
                    >
                        <WifiOffIcon aria-hidden="true" className="size-4 shrink-0" />
                        <span className="flex-1">{t('resources.form.offline')}</span>
                        <Button type="button" variant="outline" size="sm" onClick={retry}>
                            {t('network.retry')}
                        </Button>
                    </div>
                )}
                {draft && store.isDirty && (
                    <div
                        role="status"
                        className="flex items-center gap-2 rounded-lg border border-info/30 bg-info-subtle px-3 py-2 text-sm text-info-text"
                    >
                        <HistoryIcon aria-hidden="true" className="size-4 shrink-0" />
                        <span className="flex-1">{t('resources.form.draft_restored')}</span>
                        <Button
                            type="button"
                            variant="outline"
                            size="sm"
                            onClick={() => {
                                rememberDraft(key, store.fields, null, record?.version);
                                onDiscard();
                            }}
                        >
                            {t('resources.form.discard_draft')}
                        </Button>
                    </div>
                )}
                <WizardActions value={{ submit, cancel }}>
                    <FormRenderer
                        store={store}
                        resourceUrl={base}
                        optionLabels={optionLabels}
                        entryUrls={entryUrls}
                        columns={resource.form.columns}
                        recordKey={record ? recordKey(resource, record) : undefined}
                        files={{
                            target: { resource: resource.slug, record: record && recordKey(resource, record) },
                            urls: fileUrls,
                        }}
                        tableOfContents={resource.form.tableOfContents}
                        fillsPage
                    />
                </WizardActions>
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
            </FieldGroup>
            {store.conflicts.length > 0 && (
                <ConflictDialog
                    conflicts={store.conflicts}
                    onResolve={store.resolveConflicts}
                    onDismiss={store.dismissConflicts}
                />
            )}
        </form>
    );
}

/**
 * The width of a page's form: the page's content width, which it shares with the relation managers under it, or the
 * narrower `maxWidth` that the form sets. The form draws no card around its components, so that its sections are the
 * cards.
 */
export function formWidth(form: Form) {
    return cn('w-full min-w-0', form.maxWidth && MAX_WIDTHS[form.maxWidth]);
}

/** Whether a wizard is among `components`, inside layouts or not, which then shows the form's buttons. */
export function hasWizard(components: AnyComponent[]): boolean {
    return components.some(
        (component) =>
            isBuiltin(component) &&
            isLayout(component) &&
            (component.component === 'Wizard' || hasWizard(component.children)),
    );
}
