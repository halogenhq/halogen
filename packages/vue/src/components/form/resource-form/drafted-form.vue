<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// Loaded with the first save that another overtook.
const ConflictDialog = lazyPart(() => import('@/components/form/conflict-dialog.vue'));
</script>

<script setup lang="ts">
import {
    failed,
    isBuiltin,
    listOf,
    recordKey,
    recordUrl,
    rememberDraft,
    resourceCacheTag,
    shownFields,
    withList,
    type Component,
    type FormEndpoint,
    type FormValues,
    type SaveButton,
} from '@halogenhq/core';
import { fieldOf, focusError } from '@halogenhq/core/form-control';
import { cardsWidth, isOneCard } from '@halogenhq/core/page-cards';
import { usePage } from '@inertiajs/vue3';
import { computed, h, provide, ref, shallowRef, useTemplateRef, type FunctionalComponent } from 'vue';
import FormActionsBar from '@/components/form/form-actions-bar.vue';
import FormRenderer from '@/components/form/form-renderer.vue';
import FormStatus from '@/components/form/form-status.vue';
import { SuggestionsBanner, useFormOffer } from '@/components/form/suggestions';
import { hasWizard, WizardActions } from '@/components/layouts/wizard-actions';
import PanelLink from '@/components/panel-link.vue';
import Banner from '@/components/patterns/banner.vue';
import { Button } from '@/components/patterns/button';
import FormCard from '@/components/patterns/form-card.vue';
import { LIVE_FIELDS, RecordPresence, type LiveFields } from '@/components/presence-avatars';
import RecordChangedBanner from '@/components/record-changed-banner.vue';
import { RenderHook } from '@/components/render-hook';
import PartSuspense from '@/components/suspense.vue';
import { formWidth } from '@/lib/form-width';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { useFieldFocus } from '@/lib/use-field-focus';
import { useFormStatus } from '@/lib/use-form-status';
import { provideHostForm } from '@/lib/use-form-context';
import { useFormSelector, useFormStore } from '@/lib/use-form-store';
import { useKeyBindings } from '@/lib/use-key-bindings';
import { useLiveRecord } from '@/lib/use-live-record';
import { useUnsavedChanges } from '@/lib/use-unsaved-changes';
import type { ResourceFormProps } from './props';
import SubmitButtons, { ANOTHER } from './submit-buttons.vue';

const {
    resource,
    record,
    optionLabels,
    fileUrls,
    downloadUrls,
    fileDetails,
    entryUrls,
    formActions = {},
    draft,
    draftKey,
} = defineProps<ResourceFormProps & { draft?: FormValues; draftKey: string }>();
const emit = defineEmits<{ discard: [] }>();
const page = usePage<{ presence?: string | null }>();
const panel = usePanel();
const t = useTranslator();

const base = computed(() => `${panel.value.path}/${resource.slug}`);
const url = computed(() => (record ? recordUrl(base.value, resource, record) : base.value));
const key = computed(() => (record ? recordKey(resource, record) : undefined));
// A save that the network drops keeps the form's values, unsaved, and the form's status says so.
const options = computed(() => ({
    invalidateCacheTags: resourceCacheTag(resource.slug),
    onNetworkError: () => false,
}));
const endpoint = computed((): FormEndpoint =>
    record
        ? { method: 'patch', url: withList(url.value, url.value, listOf(page.url)), options: options.value }
        : { method: 'post', url: url.value, options: options.value },
);
const live = computed(() => {
    const address = `${base.value}/form-state`;
    return key.value === undefined
        ? { url: address, action: 'create' as const }
        : { url: address, action: 'update' as const, key: key.value };
});
const locked = computed(() => !!resource.form.locked);
const channel = computed(() => (record ? page.props.presence : undefined));

// The fields whose value is a shared document's, as a collaborative editor's is in a live form of a panel that
// broadcasts.
const shared = computed(
    () => new Set(channel.value && panel.value.broadcasting ? collaborativeFields(resource.form.components) : []),
);
// A locked record takes no save, so its form validates nothing either, and its wizard moves freely between steps.
const store = useFormStore(() => {
    const delay = record && !locked.value ? resource.autosave : undefined;
    return {
        components: resource.form.components,
        operation: record ? 'edit' : 'create',
        record,
        entryStatesOn: 'edit',
        endpoint: locked.value ? undefined : endpoint.value,
        live: live.value,
        actions: { ...live.value, url: `${base.value}/form-actions`, states: formActions },
        draft,
        draftKey,
        autosave: delay === undefined ? undefined : { delay, except: shared.value },
        locales: resource.form.locales,
        saveButtons: resource.form.saveButtons,
        address: page.url,
    };
});
provideHostForm(store);
const fields = useFormSelector(store, (form) => form.fields);
const busy = useFormSelector(store, (form) => form.processing || form.uploading);
const autosave = useFormSelector(store, (form) => form.autosave);
const offered = useFormSelector(store, (form) => form.saveButtons);
const { saving: processing, failure, errors, isDirty, saved } = useFormStatus(store);
const conflicts = useFormSelector(store, (form) => form.conflicts);
const recordConflicts = useFormSelector(store, (form) => form.recordConflicts);
useUnsavedChanges(isDirty);
useFormOffer(
    store,
    () => resource,
    () => record,
);
const presence = useFieldFocus(() => panel.value.broadcasting, channel, fields);
const change = useLiveRecord(store, () => resource.slug, presence);
const reviewing = ref(false);
const names = computed(() => new Set(fields.value.map(({ name }) => name)));

if (channel.value) {
    provide(LIVE_FIELDS, {
        focusedOn: (id) => presence.snapshot.value.focusedOn(id),
        conflictOf: (id) =>
            recordConflicts.value.some(({ field }) => field.name === id) ? { by: change.value?.by } : undefined,
        review: () => (reviewing.value = true),
        get record() {
            return { url: url.value, presence: channel.value! };
        },
    } satisfies LiveFields);
}

const form = useTemplateRef('form');
// The save button, which the wizard or the form's bar draws.
const saveButtons = shallowRef<InstanceType<typeof SubmitButtons> | null>(null);
const saveButton = () => saveButtons.value?.element() ?? null;
// Where the user was before the form's status.
let focused: Element | null = null;
// What sent the last save: the form's own, "Create and add another" or one of the form's save buttons.
const sender = shallowRef<'save' | 'another' | SaveButton>('save');
const wizard = computed(() => hasWizard(resource.form.components));
const operation = computed(() => (record ? 'edit' : 'create'));
const oneCard = computed(
    () => !wizard.value && !resource.formActionsAreSticky && isOneCard(resource.form, operation.value),
);

useKeyBindings(() =>
    wizard.value || locked.value
        ? []
        : [
              {
                  id: 'halogen:save',
                  label: t(record ? 'resources.form.save' : 'resources.form.create'),
                  keys: 'mod+s',
                  isEnabled: () => !busy.value,
                  run: () => form.value?.requestSubmit(saveButton()),
              },
          ],
);

// A save that the user sent, rather than the autosave, shows on the button that sent it.
const sent = computed(() => (processing.value && autosave.value !== 'saving' ? sender.value : null));
const size = computed(() => (wizard.value || oneCard.value ? 'default' : 'lg'));

const Submit: FunctionalComponent<{ label?: string }> = ({ label }) =>
    locked.value
        ? undefined
        : h(SubmitButtons, {
              ref: (drawn) => (saveButtons.value = drawn as InstanceType<typeof SubmitButtons> | null),
              label,
              size: size.value,
              edits: !!record,
              createsAnother: !record && !!resource.table.createAnother,
              saveButtons: offered.value,
              sent: sent.value,
              processing: processing.value,
              busy: busy.value,
              onPress: saveWith,
          });
Submit.props = ['label'];
const Cancel: FunctionalComponent = () =>
    h(
        Button,
        { variant: 'outline', size: size.value },
        {
            default: () => t('actions.cancel'),
            render: ({ props, children }: { props: object; children: FunctionalComponent }) =>
                h(PanelLink, { ...props, href: base.value }, () => h(children)),
        },
    );
const Status: FunctionalComponent = () =>
    locked.value
        ? undefined
        : h(FormStatus, {
              saving: processing.value,
              failure: failure.value,
              errors: errors.value,
              isDirty: isDirty.value,
              saved: saved.value,
              findsErrors: !wizard.value,
              onRetry: retry,
              onNextError: () => form.value && focusError(form.value, focused),
          });
provide(WizardActions, {
    submit: (label) => h(Submit, { label }),
    cancel: () => [h(Cancel), h(Status)],
});

const Fields: FunctionalComponent = () =>
    h(FormRenderer, {
        store,
        resourceUrl: base.value,
        optionLabels,
        entryUrls,
        columns: resource.form.columns,
        recordKey: key.value,
        files: {
            target: { resource: resource.slug, record: key.value },
            urls: fileUrls,
            downloadUrls,
            details: fileDetails,
        },
        tableOfContents: resource.form.tableOfContents,
        fillsPage: true,
    });

function retry() {
    // The button goes with the failure.
    saveButton()?.focus();
    store.retry();
}

function submit(event: Event) {
    if (locked.value) return;
    const another = !record && (event as SubmitEvent).submitter?.getAttribute('name') === ANOTHER;
    sender.value = another ? 'another' : 'save';
    if (!another) {
        store.submit(endpoint.value.method, endpoint.value.url, options.value);
        return;
    }
    // The server returns to this page, whose form then starts over blank unless the save failed.
    store.submit('post', `${base.value}?_another=1`, {
        ...options.value,
        preserveState: (page) => Object.keys(page.props.errors ?? {}).length > 0 || failed(page),
    });
}

function saveWith(button: SaveButton, element: HTMLElement) {
    sender.value = button;
    store.saveWith(button, {
        ...options.value,
        // The form then holds what the button sets, so the button goes.
        onSuccess: () => {
            if (document.activeElement === element) saveButton()?.focus();
        },
    });
}

function onFocusin(event: FocusEvent) {
    const target = event.target as Element;
    if (!target.closest('[data-form-status]')) focused = target;
    if (form.value) presence.focus(fieldOf(target, form.value, names.value));
}

function onFocusout(event: FocusEvent) {
    if (!form.value?.contains(event.relatedTarget as Node | null)) presence.focus(null);
}

function discardDraft() {
    rememberDraft(draftKey, fields.value, null, record?.version);
    emit('discard');
}

function resolveRecordConflicts(theirs: string[]) {
    store.resolveRecordConflicts(theirs);
    reviewing.value = false;
}

function collaborativeFields(components: Component[]): string[] {
    return shownFields(components, 'edit').flatMap((field) =>
        isBuiltin(field) && field.component === 'RichEditor' && field.collaborative ? [field.name] : [],
    );
}
</script>

<template>
    <form
        ref="form"
        novalidate
        :class="formWidth(resource.form)"
        @submit.prevent="submit"
        @focusin="onFocusin"
        @focusout="onFocusout"
    >
        <div class="flex flex-col gap-3 sm:gap-5">
            <RecordPresence :members="presence.snapshot.value.members" />
            <RecordChangedBanner :change="change" :conflicts="recordConflicts.length" @review="reviewing = true" />
            <SuggestionsBanner :store="store" />
            <Banner v-if="draft && isDirty">
                {{ t('resources.form.draft_restored') }}
                <template #actions>
                    <Button type="button" variant="outline" size="sm" @click="discardDraft">
                        {{ t('resources.form.discard_draft') }}
                    </Button>
                </template>
            </Banner>
            <RenderHook hook="formStart" />
            <div v-if="oneCard" :class="cardsWidth(resource.form.components, operation)">
                <FormCard>
                    <Fields />
                    <template #footer><Submit /><Cancel /><Status /></template>
                </FormCard>
            </div>
            <Fields v-else />
            <RenderHook hook="formEnd" />
            <FormActionsBar
                v-if="!wizard && !oneCard"
                :sticky="!!resource.formActionsAreSticky"
                :class="cardsWidth(resource.form.components, operation)"
            >
                <Submit />
                <Cancel />
                <Status />
            </FormActionsBar>
        </div>
        <PartSuspense v-if="conflicts.length > 0">
            <ConflictDialog
                :conflicts="conflicts"
                @resolve="store.resolveConflicts"
                @dismiss="store.dismissConflicts"
            />
        </PartSuspense>
        <PartSuspense v-if="reviewing && recordConflicts.length > 0">
            <ConflictDialog
                :conflicts="recordConflicts"
                :saves="false"
                @resolve="resolveRecordConflicts"
                @dismiss="reviewing = false"
            />
        </PartSuspense>
    </form>
</template>
