<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// Loaded with the first save that another overtook.
const ConflictDialog = lazyPart(() => import('@/components/form/conflict-dialog.vue'));
</script>

<script setup lang="ts">
import {
    failed,
    recordKey,
    recordUrl,
    resourceCacheTag,
    type FormEndpoint,
    type LiveEndpoint,
    type SaveButton,
    hasWizard,
} from '@halogenhq/core';
import type { Page } from '@inertiajs/core';
import { usePage } from '@inertiajs/vue3';
import {
    computed,
    h,
    provide,
    ref,
    useTemplateRef,
    type Component,
    type FunctionalComponent,
    type HTMLAttributes,
} from 'vue';
import FormSkeleton from '@/components/actions/form-skeleton.vue';
import FileProps from '@/components/files/file-props.vue';
import FormRenderer from '@/components/form/form-renderer.vue';
import SaveButtons from '@/components/form/save-buttons.vue';
import { WizardActions, MODAL_FOOTER } from '@/components/layouts/wizard-actions';
import { Button } from '@/components/patterns/button';
import SubmitButton from '@/components/submit-button.vue';
import PartSuspense from '@/components/suspense.vue';
import { FieldGroup } from '@/components/ui/field';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { useFormSelector, useFormStore } from '@/lib/use-form-store';
import { useUnsavedChanges } from '@/lib/use-unsaved-changes';
import type { ManagerFormProps } from './props';

interface Props extends ManagerFormProps {
    title: string;
    // The classes of the part that scrolls.
    body: HTMLAttributes['class'];
    footer: Component;
    footerClass?: HTMLAttributes['class'];
    // In place of the save's or the create's.
    submit?: string;
}

const {
    resource,
    managerUrl,
    record,
    only,
    readOnly,
    lockedForm,
    status,
    submit,
    fileUrls,
    downloadUrls,
    fileDetails,
} = defineProps<Props>();
const emit = defineEmits<{
    // `another` says that the user asked to create another.
    saved: [another: boolean];
    cancel: [];
}>();

const t = useTranslator();
const page = usePage();
const panel = usePanel();
const endpoint = computed((): FormEndpoint =>
    record ? { method: 'patch', url: recordUrl(managerUrl, resource, record) } : { method: 'post', url: managerUrl },
);
// A manager's live fields send their state under its URL, as a simple resource's do under the resource's.
const live = computed((): LiveEndpoint =>
    record
        ? { url: `${managerUrl}/form-state`, action: 'update', key: recordKey(resource, record) }
        : { url: `${managerUrl}/form-state`, action: 'create' },
);
const loading = computed(() => status !== undefined);
const operation = computed(() => (readOnly ? 'view' : record ? 'edit' : 'create'));
const form = computed(() => lockedForm ?? resource.form);
// The modal opens on the content locale that its page shows, which the page's `?locale=` names.
const store = useFormStore(() => ({
    components: form.value.components,
    operation: operation.value,
    // The table's row isn't the form's record.
    record: loading.value ? undefined : record,
    // A locked record comes as its edit form's, whatever the modal shows of it.
    entryStatesOn: lockedForm ? 'edit' : operation.value,
    endpoint: readOnly ? undefined : endpoint.value,
    live: readOnly ? undefined : live.value,
    locales: form.value.locales,
    saveButtons: form.value.saveButtons,
    address: page.url,
}));
const processing = useFormSelector(store, (form) => form.processing);
const offered = useFormSelector(store, (form) => form.saveButtons);
const conflicts = useFormSelector(store, (form) => form.conflicts);
const changed = useFormSelector(store, (form) => form.isDirty);
useUnsavedChanges(computed(() => changed.value && !readOnly));
defineExpose({ store });

const files = computed(() => ({
    target: {
        resource: managerUrl.slice(panel.value.path.length + 1),
        record: record && recordKey(resource, record),
    },
    urls: fileUrls ?? {},
    downloadUrls,
    details: fileDetails,
}));

// The save button that sent the last save, or none for the form's own.
const pressed = ref<string>();
const visit = (again = false) => ({
    only,
    preserveScroll: true,
    invalidateCacheTags: resourceCacheTag(resource.slug),
    onSuccess: (page: Page) => {
        if (!failed(page)) emit('saved', again);
    },
});

function save(again = false) {
    if (readOnly || loading.value) return;
    pressed.value = undefined;
    store.submit(endpoint.value.method, endpoint.value.url, visit(again));
}

function saveWith(button: SaveButton) {
    pressed.value = button.name;
    store.saveWith(button, visit());
}

// A wizard draws the footer's buttons itself, in the modal's footer, so each is a component of its own.
const CancelButton: FunctionalComponent = () =>
    h(Button, { type: 'button', variant: 'outline', disabled: processing.value, onClick: () => emit('cancel') }, () =>
        t(readOnly ? 'relation_managers.close' : 'actions.cancel'),
    );
const SubmitControls: FunctionalComponent<{ label?: string }> = ({ label = submit }) => {
    if (readOnly) return null;
    const another = !record && resource.table.createAnother === true;
    return [
        // The form has one submit button, the last, for the Enter key presses the first.
        another
            ? h(
                  Button,
                  {
                      type: 'button',
                      variant: 'outline',
                      disabled: processing.value || loading.value,
                      onClick: () => save(true),
                  },
                  () => t('resources.form.create_another'),
              )
            : null,
        h(SaveButtons, {
            buttons: offered.value,
            sent: processing.value ? pressed.value : undefined,
            disabled: processing.value || loading.value,
            onPress: saveWith,
        }),
        h(
            SubmitButton,
            { pending: processing.value && pressed.value === undefined, disabled: processing.value || loading.value },
            () => label ?? t(record ? 'resources.form.save' : 'resources.form.create'),
        ),
    ];
};
SubmitControls.props = ['label'];

const wizard = computed(() => !readOnly && !loading.value && hasWizard(form.value.components));
const wizardFooter = useTemplateRef('wizardFooter');
provide(WizardActions, {
    submit: (label?: string) => h(SubmitControls, { label }),
    cancel: () => h(CancelButton),
    local: true,
    get footer() {
        return wizardFooter.value;
    },
});
</script>

<template>
    <form class="contents" novalidate @submit.prevent="save()">
        <FieldGroup :class="body" :aria-busy="loading || undefined">
            <template v-if="loading">
                <span class="sr-only">{{ t('actions.modal.loading', { label: title }) }}</span>
                <FormSkeleton :components="form.components" :operation="operation" :columns="form.columns" />
            </template>
            <FileProps v-else :value="null">
                <FormRenderer
                    :store="store"
                    :resource-url="managerUrl"
                    :option-labels="optionLabels"
                    :columns="form.columns"
                    :record-key="record ? recordKey(resource, record) : undefined"
                    :files="files"
                />
            </FileProps>
        </FieldGroup>
        <component :is="footer" :class="footerClass">
            <div v-if="wizard" ref="wizardFooter" :class="MODAL_FOOTER" />
            <template v-else>
                <CancelButton />
                <SubmitControls />
            </template>
        </component>
        <PartSuspense v-if="conflicts.length > 0">
            <ConflictDialog
                :conflicts="conflicts"
                @resolve="store.resolveConflicts"
                @dismiss="store.dismissConflicts"
            />
        </PartSuspense>
    </form>
</template>
