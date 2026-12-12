import {
    breadcrumbItems,
    type ActionsEndpoint,
    type FormEndpoint,
    type LiveEndpoint,
    type Operation,
    type SharedProps,
    type PagesShowProps,
} from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { LockIcon } from 'lucide-react';
import { Suspense, useMemo } from 'react';
import { PageHeaderActions } from '@/components/actions/page-header-actions';
import { chunks, lazyExport } from '@/components/form-chunks';
import { FormRenderer } from '@/components/form-renderer';
import { MultiFactorAuthentication } from '@/components/multi-factor-authentication';
import { WizardActions } from '@/components/layouts/wizard';
import { RenderHook } from '@/components/render-hook';
import { formWidth, hasWizard } from '@/components/resource-form';
import { SubNavigation } from '@/components/sub-navigation';
import { SubmitButton } from '@/components/submit-button';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { FieldGroup } from '@/components/ui/field';
import { UpdatePasswordForm } from '@/components/update-password-form';
import { TableWidget } from '@/components/widgets/table';
import { Widgets } from '@/components/widgets/widget';
import { useUnsavedChanges } from '@/hooks/use-unsaved-changes';
import { DiscussionButton } from '@/components/discussions/discussion-button';
import { useFormStore } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';
import type { LayoutProps } from '@/types';

type Props = PagesShowProps;

const AiAccessContent = lazyExport(chunks.AiAccess, 'AiAccessContent');

/**
 * A schema page (`#[halogen::page]`): its form, which edits the mounted data, or starts from its fields' defaults,
 * and submits to the page's own URL, where its selects load their options and its file fields upload for it, the
 * actions in its header, its widgets above and below its content, and its table under the form, whose query lives
 * under `table` in the address and whose visits reload it alone. A page without a submit handler shows its form
 * read-only, as does one that the user may not submit, under the reason. The profile also has the form that changes
 * the user's password, and the user's second factors when the panel has multi-factor authentication. The form's AI
 * access, which Save doesn't send, follows them all. A record page (`#[halogen::page(record)]`), whose slug is its
 * path under its record, shows beside the record's sub-navigation, under the record's breadcrumbs.
 */
export default function Show({
    page,
    record,
    fileUrls,
    entryUrls,
    optionLabels,
    formActions,
    isProfile,
    multiFactorAuthentication,
    table,
    headerWidgets,
    footerWidgets,
    subNavigation,
}: Props) {
    const { panel } = usePage().props;
    const t = useTranslator();
    const url = `${panel.path}/${page.slug}`;
    const operation: Operation = !page.hasSubmit ? 'view' : record ? 'edit' : 'create';
    const endpoint: FormEndpoint | undefined = page.hasSubmit ? { method: 'patch', url } : undefined;
    // A page authorizes its form's live fields and actions as its submit, which reads the form's state alone.
    const live: LiveEndpoint | undefined = page.hasSubmit ? { url: `${url}/form-state` } : undefined;
    const actions: ActionsEndpoint = { url: `${url}/form-actions`, states: formActions };
    const components = useMemo(
        () => page.form.components.filter((component) => component.component !== 'AiAccess'),
        [page.form.components],
    );
    const store = useFormStore(components, operation, record ?? undefined, endpoint, live, actions);
    useUnsavedChanges(!!endpoint && store.isDirty);

    const submit = (label?: string) =>
        endpoint && (
            <SubmitButton pending={store.processing}>
                {label ?? page.submitLabel ?? t('resources.form.save')}
            </SubmitButton>
        );

    const form = components.length > 0 && (
        <form
            noValidate
            onSubmit={(event) => {
                event.preventDefault();
                if (endpoint) store.submit(endpoint.method, endpoint.url, { preserveScroll: true });
            }}
            className={formWidth(page.form)}
        >
            <FieldGroup>
                {page.submitDenial && (
                    <Alert role="note">
                        <LockIcon aria-hidden />
                        <AlertDescription>{page.submitDenial}</AlertDescription>
                    </Alert>
                )}
                <RenderHook hook="formStart" />
                <WizardActions value={{ submit, cancel: null }}>
                    <FormRenderer
                        store={store}
                        resourceUrl={url}
                        entryUrls={entryUrls}
                        optionLabels={optionLabels ?? undefined}
                        columns={page.form.columns}
                        files={{ target: { page: page.slug }, urls: fileUrls }}
                        tableOfContents={page.form.tableOfContents}
                        fillsPage
                    />
                </WizardActions>
                <RenderHook hook="formEnd" />
                {endpoint && !hasWizard(components) && <div className="flex gap-2">{submit()}</div>}
            </FieldGroup>
        </form>
    );

    return (
        <SubNavigation items={subNavigation}>
            <div className="flex flex-col gap-region">
                <RenderHook hook="pageHeaderWidgetsBefore" />
                <Widgets widgets={headerWidgets} />
                <RenderHook hook="pageHeaderWidgetsAfter" />
                {form}
                {isProfile && <UpdatePasswordForm />}
                {multiFactorAuthentication && <MultiFactorAuthentication state={multiFactorAuthentication} />}
                {components.length < page.form.components.length && (
                    <Suspense fallback={null}>
                        <AiAccessContent />
                    </Suspense>
                )}
                {table && <TableWidget data={table} name="table" prop="table" />}
                <RenderHook hook="pageFooterWidgetsBefore" />
                <Widgets widgets={footerWidgets} />
                <RenderHook hook="pageFooterWidgetsAfter" />
            </div>
        </SubNavigation>
    );
}

Show.layout = (props: Props & SharedProps): LayoutProps => ({
    title: props.page.title,
    description: props.page.subheading ?? undefined,
    breadcrumbs: breadcrumbItems(props.breadcrumbs),
    actions:
        props.page.headerActions?.length || props.discussion ? (
            <>
                {props.discussion && <DiscussionButton discussion={props.discussion} />}
                {props.page.headerActions?.length ? (
                    <PageHeaderActions actions={props.page.headerActions} states={props.actionStates ?? {}} />
                ) : null}
            </>
        ) : undefined,
    maxContentWidth: props.page.maxContentWidth,
});
