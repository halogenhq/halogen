import {
    breadcrumbItems,
    isBuiltin,
    type ActionsEndpoint,
    type FormEndpoint,
    type FormStore,
    type LiveEndpoint,
    type Operation,
    type SharedProps,
    type PagesShowProps,
    hasWizard,
} from '@halogenhq/core';
import { hasSections, linkedHeadings, sectionHeadings } from '@halogenhq/core/form-layout';
import { cardsWidth, formPageWidth, hasTitlesBeside, isOneCard, formWidth } from '@halogenhq/core/page-cards';
import { usePage } from '@inertiajs/react';
import { LockIcon } from 'lucide-react';
import { useMemo, useRef } from 'react';
import { DiscussionPlaceholder } from '@/components/discussions/discussion-placeholder';
import { chunks as controls } from '@/components/form/form-chunks';
import { FileProps, FORM_FILES } from '@/components/files/file-refresh';
import { FormActionsBar, FormStatus } from '@/components/form/form-actions-bar';
import { FormRenderer } from '@/components/form/form-renderer';
import { TableOfContents } from '@/components/layouts/table-of-contents';
import { WizardActions } from '@/components/layouts/wizard-actions';
import { sectionId } from '@/components/fields/section';
import { FormCard } from '@/components/patterns/form-card';
import { ASIDE_COLUMN, InCard, Section } from '@/components/patterns/section';
import { RenderHook } from '@/components/render-hook';
import { SubNavigation } from '@/components/sub-navigation';
import { SubmitButton } from '@/components/submit-button';
import { Suspense } from '@/components/suspense';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { FieldGroup } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import { UpdatePasswordForm } from '@/components/update-password-form';
import { Widgets } from '@/components/widgets/widget';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { useFormStatus } from '@/hooks/use-form-status';
import { useFormSelector, useFormStore } from '@/hooks/use-form-store';
import { useUnsavedChanges } from '@/hooks/use-unsaved-changes';
import AppLayout from '@/layouts/app-layout';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';
import type { PageLayout } from '@/types';

type Props = PagesShowProps;

const ConflictDialog = lazyExport(() => import('@/components/form/conflict-dialog'), 'ConflictDialog');
const AiAccessContent = lazyExport(controls.AiAccess, 'AiAccessContent');
const TableWidget = lazyExport(chunks.tableWidget, 'TableWidget');
const DiscussionButton = lazyExport(chunks.discussionButton, 'DiscussionButton');
const PageHeaderActions = lazyExport(chunks.headerActions, 'PageHeaderActions');
const MultiFactorAuthentication = lazyExport(chunks.multiFactorAuthentication, 'MultiFactorAuthentication');
const Devices = lazyExport(chunks.devices, 'Devices');
const DiscussionMail = lazyExport(chunks.discussionMail, 'DiscussionMail');
const AccountDeletion = lazyExport(chunks.accountDeletion, 'AccountDeletion');

// A schema page's form edits the mounted data, or starts from its fields' defaults, and submits to the page's own URL.
// A page without a submit handler shows its form read-only, as does one that the user may not submit, under the reason.
// The table's query lives under `table` in the address, and its visits reload it alone. A record page's slug is its
// path under its record.
export default function Show({
    page,
    record,
    fileUrls,
    downloadUrls,
    fileDetails,
    entryUrls,
    optionLabels,
    formActions,
    isProfile,
    withoutPasswordLogin,
    multiFactorAuthentication,
    devices,
    discussionMail,
    accountDeletion,
    aiAccess,
    table,
    headerWidgets,
    footerWidgets,
    subNavigation,
}: Props) {
    const { panel, auth } = usePage().props;
    const t = useTranslator();
    const url = `${panel.path}/${page.slug}`;
    const operation: Operation = !page.submit ? 'view' : record ? 'edit' : 'create';
    const endpoint: FormEndpoint | undefined = page.submit ? { method: 'patch', url } : undefined;
    // A page authorizes its form's live fields and actions as its submit, which reads the form's state alone.
    const live: LiveEndpoint | undefined = page.submit ? { url: `${url}/form-state` } : undefined;
    const actions: ActionsEndpoint = { url: `${url}/form-actions`, states: formActions };
    const components = useMemo(
        () => page.form.components.filter((component) => component.component !== 'AiAccess'),
        [page.form.components],
    );
    const hasAiAccess = components.length < page.form.components.length;
    const store = useFormStore({
        components,
        operation,
        record: record ?? undefined,
        entryStatesOn: operation,
        endpoint,
        live,
        actions,
    });
    const status = useFormStatus(store);
    const conflicts = useFormSelector(store, (form) => form.conflicts);
    useUnsavedChanges(!!endpoint && status.isDirty);
    const save = useRef<HTMLButtonElement>(null);
    const hasAside = components.some(
        (component) => isBuiltin(component) && component.component === 'Section' && component.aside,
    );
    // A profile's form shares the page with the panel's own, so it is one card that holds its button, in the column of the
    // cards under it, with its sections' titles beside it as theirs. Any other form of one card is a card too, whose
    // button a phone's bar holds instead.
    const phone = useIsBelow('sm');
    const hasFormCard = !!endpoint && !hasWizard(components) && (isProfile || isOneCard(page.form, operation));
    const titlesBeside = isProfile && hasTitlesBeside(components, operation);
    const hasFooter = hasFormCard && (isProfile || !phone);
    // Beside the panel's own sections, which have a title each.
    const details =
        isProfile && hasFormCard && components.length > 0 && !hasSections(components, operation)
            ? t('auth.profile.details')
            : undefined;

    const submit = (label?: string) =>
        endpoint && (
            <SubmitButton ref={save} size={hasFooter ? 'default' : 'lg'} pending={status.saving}>
                {label ?? page.submitLabel ?? t('resources.form.save')}
            </SubmitButton>
        );
    const statusLine = endpoint && (
        <FormStatus
            {...status}
            onRetry={() => {
                // The button goes with the failure.
                save.current?.focus();
                store.retry();
            }}
        />
    );

    const fields = (
        <FileProps value={FORM_FILES}>
            <FormRenderer
                store={store}
                resourceUrl={url}
                entryUrls={entryUrls}
                optionLabels={optionLabels ?? undefined}
                columns={page.form.columns}
                files={{
                    target: { page: page.slug },
                    urls: fileUrls,
                    downloadUrls,
                    details: fileDetails,
                    person: isProfile ? auth.user?.name : undefined,
                }}
                tableOfContents={page.form.tableOfContents && !isProfile}
                fillsPage
            />
        </FileProps>
    );
    const footer = hasFooter && (
        <>
            {submit()}
            {statusLine}
        </>
    );
    const form = components.length > 0 && (
        <form
            noValidate
            onSubmit={(event) => {
                event.preventDefault();
                if (endpoint)
                    store.submit(endpoint.method, endpoint.url, { preserveScroll: true, onNetworkError: () => false });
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
                <WizardActions value={{ submit, cancel: statusLine }}>
                    {details ? (
                        <Section id={sectionId(details)} aside title={details} footer={footer}>
                            <InCard value>{fields}</InCard>
                        </Section>
                    ) : hasFormCard ? (
                        <div
                            className={
                                isProfile ? cn(!titlesBeside && ASIDE_COLUMN) : cardsWidth(components, operation)
                            }
                        >
                            <FormCard footer={footer} titlesBeside={titlesBeside}>
                                {fields}
                            </FormCard>
                        </div>
                    ) : (
                        fields
                    )}
                </WizardActions>
                <RenderHook hook="formEnd" />
                {endpoint && !hasFooter && !hasWizard(components) && (
                    <FormActionsBar sticky className={cn(cardsWidth(components, operation), hasAside && ASIDE_COLUMN)}>
                        {submit()}
                        {statusLine}
                    </FormActionsBar>
                )}
            </FieldGroup>
            <Suspense>
                {conflicts.length > 0 && (
                    <ConflictDialog
                        conflicts={conflicts}
                        onResolve={store.resolveConflicts}
                        onDismiss={store.dismissConflicts}
                    />
                )}
            </Suspense>
        </form>
    );

    return (
        <SubNavigation items={subNavigation}>
            <div className={cn('flex flex-col', isProfile ? 'gap-5' : 'gap-3 sm:gap-5')}>
                <RenderHook hook="pageHeaderWidgetsBefore" />
                <Widgets widgets={headerWidgets} />
                <RenderHook hook="pageHeaderWidgetsAfter" />
                {isProfile && (
                    <ProfileContents
                        store={store}
                        details={details}
                        sections={[
                            !withoutPasswordLogin && t('auth.profile.password.title'),
                            multiFactorAuthentication && t('auth.multi_factor.title'),
                            devices && t('auth.devices.title'),
                            discussionMail && t('auth.discussion_mail.title'),
                            hasAiAccess && aiAccess && t('ai.title'),
                            accountDeletion && t('auth.account_deletion.title'),
                        ]}
                    />
                )}
                {form}
                {isProfile && !withoutPasswordLogin && <UpdatePasswordForm />}
                {multiFactorAuthentication && (
                    <Suspense fallback={null}>
                        <MultiFactorAuthentication state={multiFactorAuthentication} aside={isProfile} />
                    </Suspense>
                )}
                {devices && (
                    <Suspense fallback={null}>
                        <Devices state={devices} />
                    </Suspense>
                )}
                {discussionMail && (
                    <Suspense fallback={null}>
                        <DiscussionMail state={discussionMail} />
                    </Suspense>
                )}
                {hasAiAccess && (
                    <Suspense fallback={null}>
                        <AiAccessContent />
                    </Suspense>
                )}
                {accountDeletion && (
                    <Suspense fallback={null}>
                        <AccountDeletion state={accountDeletion} />
                    </Suspense>
                )}
                {/* What follows the table shows with it, so that nothing moves as the table takes its placeholder. */}
                <Suspense
                    fallback={
                        <div
                            role="status"
                            aria-label={t('table.loading', { label: table?.resource.pluralModelLabel ?? '' })}
                        >
                            <Skeleton className="h-48" />
                        </div>
                    }
                >
                    {table && <TableWidget data={table} name="table" prop="table" />}
                    <RenderHook hook="pageFooterWidgetsBefore" />
                    <Widgets widgets={footerWidgets} />
                    <RenderHook hook="pageFooterWidgetsAfter" />
                </Suspense>
            </div>
        </SubNavigation>
    );
}

type ProfileContentsProps = {
    store: FormStore;
    details: string | undefined;
    sections: (string | false | null | undefined)[];
};

// The links to the profile's sections, the form's and then the panel's own.
function ProfileContents({ store, details, sections }: ProfileContentsProps) {
    const headings = useFormSelector(store, (form, shown) => sectionHeadings(form.components, shown, form.operation));
    return <TableOfContents isLine headings={linkedHeadings([details, ...headings, ...sections])} />;
}

Show.layout = (props: Props & SharedProps): PageLayout => [
    AppLayout,
    {
        title: props.page.title,
        description: props.page.subheading ?? undefined,
        breadcrumbs: breadcrumbItems(props.breadcrumbs),
        actions:
            props.page.headerActions?.length || props.discussion ? (
                <Suspense>
                    <PageHeaderActions
                        actions={props.page.headerActions ?? []}
                        states={props.actionStates ?? {}}
                        record={props.actionRecord}
                        controls={
                            props.discussion && (
                                <Suspense fallback={<DiscussionPlaceholder />}>
                                    <DiscussionButton discussion={props.discussion} />
                                </Suspense>
                            )
                        }
                    />
                </Suspense>
            ) : undefined,
        maxContentWidth: props.page.maxContentWidth,
        formWidth: formPageWidth(props.page.form, props.page.submit ? 'edit' : 'view', [
            props.isProfile,
            props.aiAccess,
            props.table,
            props.headerWidgets,
            props.footerWidgets,
            props.subNavigation,
        ]),
    },
];
