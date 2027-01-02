<script lang="ts">
import { chunks as controls } from '@/components/form/form-chunks';
import { lazyPart } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

const ConflictDialog = lazyPart(() => import('@/components/form/conflict-dialog.vue'));
const AiAccess = lazyPart(controls.AiAccess);
const TableWidget = lazyPart(chunks.tableWidget);
const PageHeaderActions = lazyPart(chunks.headerActions);
const MultiFactorAuthentication = lazyPart(chunks.multiFactorAuthentication);
const Devices = lazyPart(chunks.devices);
const DiscussionMail = lazyPart(chunks.discussionMail);
const AccountDeletion = lazyPart(chunks.accountDeletion);
</script>

<script setup lang="ts">
import {
    breadcrumbItems,
    isBuiltin,
    type FormEndpoint,
    type Operation,
    type PagesShowProps,
    type SharedProps,
    hasWizard,
} from '@halogenhq/core';
import { hasSections, linkedHeadings, sectionHeadings } from '@halogenhq/core/form-layout';
import { cardsWidth, formPageWidth, hasTitlesBeside, isOneCard, formWidth } from '@halogenhq/core/page-cards';
import { LockIcon } from '@lucide/vue';
import { computed, h, provide, shallowRef, type FunctionalComponent } from 'vue';
import FileProps from '@/components/files/file-props.vue';
import { FORM_FILES } from '@/components/files/file-refresh';
import FormActionsBar from '@/components/form/form-actions-bar.vue';
import FormRenderer from '@/components/form/form-renderer.vue';
import FormStatus from '@/components/form/form-status.vue';
import TableOfContents from '@/components/layouts/table-of-contents.vue';
import { WizardActions } from '@/components/layouts/wizard-actions';
import FormCard from '@/components/patterns/form-card.vue';
import { ASIDE_COLUMN, InCard, Section } from '@/components/patterns/section';
import { RenderHook } from '@/components/render-hook';
import SubNavigation from '@/components/sub-navigation.vue';
import SubmitButton from '@/components/submit-button.vue';
import PartSuspense from '@/components/suspense.vue';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { FieldGroup } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import UpdatePasswordForm from '@/components/update-password-form.vue';
import { Widgets } from '@/components/widgets/widget';
import AppLayout from '@/layouts/app-layout.vue';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import { useAuth, usePanel } from '@/lib/panel-context';
import { discussionControl } from '@/lib/record-header';
import { suspended } from '@/lib/suspended';
import { useIsBelow } from '@/lib/use-breakpoint';
import { useFormStatus } from '@/lib/use-form-status';
import { useFormSelector, useFormStore } from '@/lib/use-form-store';
import { useUnsavedChanges } from '@/lib/use-unsaved-changes';
import type { PageLayout } from '@/types';
import { sectionId } from '@/components/fields/section.vue';
import { cn } from '@/lib/cn';

type Props = PagesShowProps;

// A schema page's form edits the mounted data, or starts from its fields' defaults, and submits to the page's own URL.
// A page without a submit handler shows its form read-only, as does one that the user may not submit, under the reason.
// The table's query lives under `table` in the address, and its visits reload it alone. A record page's slug is its
// path under its record.
defineOptions({
    layout: ({
        page,
        breadcrumbs,
        actionStates,
        actionRecord,
        discussion,
        isProfile,
        aiAccess,
        table,
        headerWidgets,
        footerWidgets,
        subNavigation,
    }: Props & SharedProps): PageLayout => [
        AppLayout,
        {
            title: page.title,
            description: page.subheading ?? undefined,
            breadcrumbs: breadcrumbItems(breadcrumbs),
            actions:
                page.headerActions?.length || discussion
                    ? suspended(() =>
                          h(
                              PageHeaderActions,
                              {
                                  actions: page.headerActions ?? [],
                                  states: actionStates ?? {},
                                  record: actionRecord,
                              },
                              discussion ? { controls: () => discussionControl(discussion) } : {},
                          ),
                      )
                    : undefined,
            maxContentWidth: page.maxContentWidth,
            formWidth: formPageWidth(page.form, page.submit ? 'edit' : 'view', [
                isProfile,
                aiAccess,
                table,
                headerWidgets,
                footerWidgets,
                subNavigation,
            ]),
        },
    ],
});
const {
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
} = defineProps<Props>();
const panel = usePanel();
const auth = useAuth();
const t = useTranslator();
const url = computed(() => `${panel.value.path}/${page.slug}`);
const operation = computed((): Operation => (!page.submit ? 'view' : record ? 'edit' : 'create'));
const endpoint = computed((): FormEndpoint | undefined =>
    page.submit ? { method: 'patch', url: url.value } : undefined,
);
const components = computed(() => page.form.components.filter((component) => component.component !== 'AiAccess'));
const hasAiAccess = computed(() => components.value.length < page.form.components.length);
const store = useFormStore(() => ({
    components: components.value,
    operation: operation.value,
    record: record ?? undefined,
    entryStatesOn: operation.value,
    endpoint: endpoint.value,
    // A page authorizes its form's live fields and actions as its submit, which reads the form's state alone.
    live: page.submit ? { url: `${url.value}/form-state` } : undefined,
    actions: { url: `${url.value}/form-actions`, states: formActions },
}));
const { saving, failure, errors, isDirty, saved } = useFormStatus(store);
const conflicts = useFormSelector(store, (form) => form.conflicts);
useUnsavedChanges(() => !!endpoint.value && isDirty.value);

const wizard = computed(() => hasWizard(components.value));
const hasAside = computed(() =>
    components.value.some((component) => isBuiltin(component) && component.component === 'Section' && component.aside),
);
// A profile's form shares the page with the panel's own, so it is one card that holds its button, in the column of the
// cards under it, with its sections' titles beside it as theirs. Any other form of one card is a card too, whose
// button a phone's bar holds instead.
const phone = useIsBelow('sm');
const hasFormCard = computed(
    () => !!endpoint.value && !wizard.value && (isProfile || isOneCard(page.form, operation.value)),
);
const titlesBeside = computed(() => isProfile && hasTitlesBeside(components.value, operation.value));
const hasFooter = computed(() => hasFormCard.value && (isProfile || !phone.value));
// Beside the panel's own sections, which have a title each.
const details = computed(() =>
    isProfile && hasFormCard.value && components.value.length > 0 && !hasSections(components.value, operation.value)
        ? t('auth.profile.details')
        : undefined,
);

const save = shallowRef<HTMLElement | null>(null);
const Submit: FunctionalComponent<{ label?: string }> = ({ label }) =>
    endpoint.value &&
    h(
        SubmitButton,
        {
            ref: (drawn) => void (save.value = elementOf(drawn as Element | null)),
            size: hasFooter.value ? 'default' : 'lg',
            pending: saving.value,
        },
        () => label ?? page.submitLabel ?? t('resources.form.save'),
    );
const Status = () =>
    endpoint.value &&
    h(FormStatus, {
        saving: saving.value,
        failure: failure.value,
        errors: errors.value,
        isDirty: isDirty.value,
        saved: saved.value,
        onRetry: () => {
            // The button goes with the failure.
            save.value?.focus();
            store.retry();
        },
    });
provide(WizardActions, { submit: (label) => h(Submit, { label }), cancel: () => h(Status) });

const Fields = () =>
    h(FileProps, { value: FORM_FILES }, () =>
        h(FormRenderer, {
            store,
            resourceUrl: url.value,
            entryUrls,
            optionLabels: optionLabels ?? undefined,
            columns: page.form.columns,
            files: {
                target: { page: page.slug },
                urls: fileUrls,
                downloadUrls,
                details: fileDetails,
                person: isProfile ? auth.value.user?.name : undefined,
            },
            tableOfContents: page.form.tableOfContents && !isProfile,
            fillsPage: true,
        }),
    );

// The links to the profile's sections, the form's and then the panel's own.
const formHeadings = useFormSelector(store, (form, shown) => sectionHeadings(form.components, shown, form.operation));
const headings = computed(() =>
    linkedHeadings([
        details.value,
        ...formHeadings.value,
        !withoutPasswordLogin && t('auth.profile.password.title'),
        multiFactorAuthentication && t('auth.multi_factor.title'),
        devices && t('auth.devices.title'),
        discussionMail && t('auth.discussion_mail.title'),
        hasAiAccess.value && aiAccess && t('ai.title'),
        accountDeletion && t('auth.account_deletion.title'),
    ]),
);

function submit() {
    if (!endpoint.value) return;
    store.submit(endpoint.value.method, endpoint.value.url, { preserveScroll: true, onNetworkError: () => false });
}
</script>

<template>
    <SubNavigation :items="subNavigation">
        <div :class="cn('flex flex-col', isProfile ? 'gap-5' : 'gap-3 sm:gap-5')">
            <RenderHook hook="pageHeaderWidgetsBefore" />
            <Widgets :widgets="headerWidgets" />
            <RenderHook hook="pageHeaderWidgetsAfter" />
            <TableOfContents v-if="isProfile" is-line :headings="headings" />
            <form v-if="components.length > 0" novalidate :class="formWidth(page.form)" @submit.prevent="submit">
                <FieldGroup>
                    <Alert v-if="page.submitDenial" role="note">
                        <LockIcon aria-hidden="true" />
                        <AlertDescription>{{ page.submitDenial }}</AlertDescription>
                    </Alert>
                    <RenderHook hook="formStart" />
                    <Section v-if="details" :id="sectionId(details)" aside :title="details">
                        <InCard :value="true"><Fields /></InCard>
                        <template #footer>
                            <Submit />
                            <Status />
                        </template>
                    </Section>
                    <div
                        v-else-if="hasFormCard"
                        :class="isProfile ? !titlesBeside && ASIDE_COLUMN : cardsWidth(components, operation)"
                    >
                        <FormCard :titles-beside="titlesBeside">
                            <Fields />
                            <template v-if="hasFooter" #footer>
                                <Submit />
                                <Status />
                            </template>
                        </FormCard>
                    </div>
                    <Fields v-else />
                    <RenderHook hook="formEnd" />
                    <FormActionsBar
                        v-if="endpoint && !hasFooter && !wizard"
                        sticky
                        :class="cn(cardsWidth(components, operation), hasAside && ASIDE_COLUMN)"
                    >
                        <Submit />
                        <Status />
                    </FormActionsBar>
                </FieldGroup>
                <PartSuspense v-if="conflicts.length > 0">
                    <ConflictDialog
                        :conflicts="conflicts"
                        @resolve="store.resolveConflicts"
                        @dismiss="store.dismissConflicts"
                    />
                </PartSuspense>
            </form>
            <UpdatePasswordForm v-if="isProfile && !withoutPasswordLogin" />
            <PartSuspense v-if="multiFactorAuthentication">
                <MultiFactorAuthentication :state="multiFactorAuthentication" :aside="isProfile" />
            </PartSuspense>
            <PartSuspense v-if="devices"><Devices :state="devices" /></PartSuspense>
            <PartSuspense v-if="discussionMail"><DiscussionMail :state="discussionMail" /></PartSuspense>
            <PartSuspense v-if="hasAiAccess"><AiAccess /></PartSuspense>
            <PartSuspense v-if="accountDeletion"><AccountDeletion :state="accountDeletion" /></PartSuspense>
            <!-- What follows the table shows with it, so that nothing moves as the table takes its placeholder. -->
            <PartSuspense>
                <div class="contents">
                    <TableWidget v-if="table" :data="table" name="table" prop="table" />
                    <RenderHook hook="pageFooterWidgetsBefore" />
                    <Widgets :widgets="footerWidgets" />
                    <RenderHook hook="pageFooterWidgetsAfter" />
                </div>
                <template #fallback>
                    <div
                        role="status"
                        :aria-label="t('table.loading', { label: table?.resource.pluralModelLabel ?? '' })"
                    >
                        <Skeleton class="h-48" />
                    </div>
                </template>
            </PartSuspense>
        </div>
    </SubNavigation>
</template>
