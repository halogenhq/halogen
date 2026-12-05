import { usePage } from '@inertiajs/react';
import { ActionGroupMenu } from '@/components/actions/action-group-menu';
import { useActionRunner } from '@/components/actions/action-runner';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { useFoldedActions } from '@/components/actions/header-actions';
import { FormRenderer } from '@/components/form-renderer';
import { WizardActions } from '@/components/layouts/wizard';
import { hasWizard } from '@/components/resource-form';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { UpdatePasswordForm } from '@/components/update-password-form';
import { useActionKeyBindings } from '@/hooks/use-key-bindings';
import { useUnsavedChanges } from '@/hooks/use-unsaved-changes';
import { useFormStore, type ActionsEndpoint, type FormEndpoint } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';
import type { Action, LayoutProps, Operation, Page, RecordActionState, ResourceRecord, SharedData } from '@/types';

type Props = {
    page: Page;
    /** The data that the page's `mount` gives its form, with only the form's fields and its entries' states. */
    record: ResourceRecord | null;
    /** The URLs that the entries link to, by name. */
    entryUrls: Record<string, string>;
    /** What each of the form's actions that run on the server is for the user, by name. */
    formActions: Record<string, RecordActionState>;
    /** Whether the page is the panel's profile, which the form that changes the user's password follows. */
    isProfile: boolean;
};

/**
 * A schema page (`#[halogen::page]`): its form, which edits the mounted data, or starts from its fields' defaults,
 * and submits to the page's own URL, and the actions in its header. A page without a submit handler shows its form
 * read-only. The profile also has the form that changes the user's password.
 */
export default function Show({ page, record, entryUrls, formActions, isProfile }: Props) {
    const { panel } = usePage().props;
    const t = useTranslator();
    const url = `${panel.path}/${page.slug}`;
    const operation: Operation = !page.hasSubmit ? 'view' : record ? 'edit' : 'create';
    const endpoint: FormEndpoint | undefined = page.hasSubmit ? { method: 'patch', url } : undefined;
    // A page authorizes its form's actions under its own policy, which reads the form's state alone.
    const actions: ActionsEndpoint = { url: `${url}/form-actions`, action: 'update', states: formActions };
    const store = useFormStore(page.form.components, operation, record ?? undefined, endpoint, undefined, actions);
    useUnsavedChanges(!!endpoint && store.isDirty);
    if (page.form.components.length === 0) return null;

    const submit = endpoint && (
        <Button type="submit" disabled={store.processing}>
            {t('resources.form.save')}
        </Button>
    );

    const form = (
        <form
            onSubmit={(event) => {
                event.preventDefault();
                if (endpoint) store.submit(endpoint.method, endpoint.url, { preserveScroll: true });
            }}
            className="max-w-2xl rounded-lg border bg-card p-6"
        >
            <FieldGroup>
                <WizardActions value={{ submit, cancel: null }}>
                    <FormRenderer store={store} resourceUrl={url} entryUrls={entryUrls} columns={page.form.columns} />
                </WizardActions>
                {submit && !hasWizard(page.form.components) && <div className="flex gap-2">{submit}</div>}
            </FieldGroup>
        </form>
    );

    return isProfile ? (
        <div className="flex flex-col gap-6">
            {form}
            <UpdatePasswordForm />
        </div>
    ) : (
        form
    );
}

/**
 * The actions in the page's header, which run at the page's URL on no record, as buttons that wrap, folded into a menu
 * on a phone, with the modal they open.
 */
function HeaderActions({ page }: { page: Page }) {
    const { panel } = usePage().props;
    const url = `${panel.path}/${page.slug}`;
    const runner = useActionRunner(page.slug, url);
    const actions = (page.headerActions ?? []).filter((item): item is Action => !('group' in item));
    const items = useFoldedActions(actions, () => true);
    const states = Object.fromEntries(actions.map((action) => [action.name, {}]));
    const endpoint = (action: Action) => `${url}/actions/${encodeURIComponent(action.name)}`;
    const run = (action: Action, trigger: HTMLElement | null) => runner.run(action, endpoint(action), trigger);
    const running = actions.find((action) => runner.running === endpoint(action))?.name;
    useActionKeyBindings(actions, states, run, running);
    return (
        <div className="flex flex-wrap items-center gap-3">
            {items.map((item, index) =>
                'group' in item ? (
                    <ActionGroupMenu
                        key={index}
                        group={item}
                        actions={item.group}
                        states={states}
                        running={running}
                        onRun={run}
                    />
                ) : (
                    <ActionTrigger
                        key={item.name}
                        action={item}
                        state={{}}
                        view="button"
                        running={running === item.name}
                        onRun={(trigger) => run(item, trigger)}
                    />
                ),
            )}
            {runner.modal}
        </div>
    );
}

Show.layout = (props: Props & SharedData): LayoutProps => ({
    title: props.page.title,
    actions: props.page.headerActions?.length ? <HeaderActions page={props.page} /> : undefined,
    maxContentWidth: props.page.maxContentWidth,
});
