<script lang="ts">
import { shownFields, type Component, type UploadTarget } from '@halogenhq/core';
import type { UploadOwner } from '@/components/actions/action-runner';

const NONE: Component[] = [];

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
</script>

<script setup lang="ts">
import { colorClass, failed, resetFailedParts, resourceCacheTag, type Action, type FormValues } from '@halogenhq/core';
import { actionLabel } from '@halogenhq/core/action-items';
import { runBody, runUrl } from '@halogenhq/core/action-run';
import {
    computed,
    h,
    onMounted,
    provide,
    ref,
    shallowRef,
    useTemplateRef,
    type Component as VueComponent,
    type ComponentPublicInstance,
    type FunctionalComponent,
    type HTMLAttributes,
} from 'vue';
import { ActionModal, type ModalProps } from '@/components/actions/action-modal';
import { alignmentOf, optimistically } from '@/components/actions/action-modal-header';
import { ActionIcon } from '@/components/actions/builtin-actions';
import FormRenderer from '@/components/form/form-renderer.vue';
import InfolistRenderer from '@/components/infolist-renderer.vue';
import { hasWizard, MODAL_FOOTER, WizardActions } from '@/components/layouts/wizard-actions';
import { Button } from '@/components/patterns/button';
import { Toolbar } from '@/components/patterns/toolbar';
import { RenderHook } from '@/components/render-hook';
import SubmitButton from '@/components/submit-button.vue';
import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
import { FieldGroup } from '@/components/ui/field';
import { cn } from '@/lib/cn';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import { provideHostForm } from '@/lib/use-form-context';
import { useFormSelector, useFormStore } from '@/lib/use-form-store';
import { useUnsavedChanges } from '@/lib/use-unsaved-changes';
import FooterAction from './footer-action.vue';
import FormSkeleton from './form-skeleton.vue';

// The form of the modal of `form-modal.vue`. A footer action opens its modal over this one from this modal's input,
// which Precognition validates first, and runs in its place: once it has run, both close.
interface Props extends ModalProps {
    heading: string;
    submit: string;
    // The classes of the part that scrolls.
    body: HTMLAttributes['class'];
    footer: VueComponent;
    footerClass?: HTMLAttributes['class'];
    // As a bottom sheet's footer wraps them, rather than in one row.
    stacks?: boolean;
}

const { action, url, name, resourceUrl, slug, uploads, options, loaded, submit, stacks = false } = defineProps<Props>();
const emit = defineEmits<{
    'update:open': [open: boolean];
    // The user's own, which asks first when the form has changed.
    close: [open: boolean];
    // Once the form shows, after the record that the modal loads has arrived.
    shown: [];
}>();

const t = useTranslator();
const components = computed(() => action.schema ?? NONE);
const record = computed(() => {
    const fill = loaded.modal?.fill;
    return fill ? filled(components.value, fill) : undefined;
});
const store = useFormStore(() => ({
    components: components.value,
    operation: 'create',
    record: record.value,
    endpoint: {
        method: 'post',
        url,
        ...((options.selection || options.input) && {
            wrap: (input: FormValues) => runBody(options.selection, { ...input, ...options.input }),
        }),
    },
    live: { url: `${url}/form-state` },
    runs: action,
    signal: loaded.signal,
}));
provideHostForm(store);
const processing = useFormSelector(store, (form) => form.processing);
const busy = useFormSelector(store, (form) => form.processing || form.validating);
const isDirty = useFormSelector(store, (form) => form.isDirty);
useUnsavedChanges(isDirty);
const target = computed(() => uploads && uploadTarget(uploads, name, options.key));

const submitRef = shallowRef<Element | ComponentPublicInstance | null>(null);
// The modal asks before it closes by the form as it is then, not as it was last drawn.
defineExpose({ store, submitButton: () => elementOf(submitRef.value) });
onMounted(() => {
    if (!loaded.loading) emit('shown');
});

const succeeded = () => {
    emit('update:open', false);
    options.onSuccess?.();
};

function send() {
    if (loaded.loading) return;
    if (options.optimistic)
        return optimistically({ action, url, slug, options, loaded }, () => emit('update:open', false), t);
    store.submit(
        'post',
        runUrl(url, options.version),
        {
            ...(options.only && { only: options.only }),
            preserveScroll: true,
            invalidateCacheTags: resourceCacheTag(slug),
            onSuccess: (page) => {
                if (!failed(page)) succeeded();
            },
        },
        (input) => runBody(options.selection, { ...input, ...options.input }),
    );
}

// `opening` is a key that draws the modal anew where the last one's code didn't load, which left it open.
const stacked = shallowRef<{ action: Action; input: FormValues; trigger: HTMLElement; opening: number } | null>(null);
const stackedOpen = ref(false);

function openFooter(footerAction: Action, trigger: HTMLElement) {
    const denial = loaded.modal?.footerActions?.[footerAction.name]?.authorizationNotification;
    if (denial) return void toast({ status: 'danger', title: denial });
    const { fields, submitted: input } = store.getSnapshot();
    const opened = () => {
        resetFailedParts();
        stacked.value = { action: footerAction, input, trigger, opening: (stacked.value?.opening ?? 0) + 1 };
        stackedOpen.value = true;
    };
    if (fields.length === 0) return opened();
    store.validate(
        fields.map((field) => field.name),
        opened,
    );
}

const finalFocus = () => (stacked.value?.trigger.isConnected ? stacked.value.trigger : null);

// A record's modal says what each footer action is on the record: one without a state is hidden, a disabled one tells
// why, and a denied one toasts its denial. Any other modal shows them all, and the server authorizes each run.
const footerActions = computed(() => {
    const states = loaded.modal?.footerActions;
    return (action.extraFooterActions ?? []).filter((footerAction) => !states || states[footerAction.name]);
});
const disabledReason = (footerAction: Action) => {
    const state = loaded.modal?.footerActions?.[footerAction.name];
    return state?.disabled ? (state.tooltip ?? footerAction.tooltip ?? '') : undefined;
};

// A wizard draws the buttons itself, so each is a component of its own.
const CancelButton: FunctionalComponent = () =>
    h(
        Button,
        { type: 'button', variant: 'outline', disabled: processing.value, onClick: () => emit('close', false) },
        () => t('actions.cancel'),
    );
// A wizard in the modal may name its submit button itself.
const SubmitControl: FunctionalComponent<{ label?: string }> = ({ label }) =>
    h(
        SubmitButton,
        {
            ref: (drawn) => (submitRef.value = drawn),
            class: action.color ? colorClass(action.color, 'solid') : undefined,
            pending: processing.value,
            disabled: busy.value || loaded.loading,
        },
        () => label ?? submit,
    );
SubmitControl.props = ['label'];
const footerControl = (footerAction: Action) => ({
    action: footerAction,
    disabled: busy.value || loaded.loading,
    reason: disabledReason(footerAction),
    onRun: (trigger: HTMLElement) => openFooter(footerAction, trigger),
});

// A wizard draws the footer's buttons itself, in the modal's footer.
const wizard = computed(() => hasWizard(components.value));
const wizardFooter = useTemplateRef('wizardFooter');
const FooterControls: FunctionalComponent<{ label?: string }> = ({ label }) => [
    ...footerActions.value.map((each) => h(FooterAction, { key: each.name, ...footerControl(each) })),
    h(SubmitControl, { label }),
];
FooterControls.props = ['label'];
provide(WizardActions, {
    submit: (label?: string) => h(FooterControls, { label }),
    cancel: () => h(CancelButton),
    local: true,
    get footer() {
        return wizardFooter.value;
    },
});

// The row under a modal without a wizard keeps Cancel longest, then the footer actions, and always the action's own.
const items = computed((): { key: string; action?: Action }[] => [
    { key: 'cancel' },
    ...footerActions.value.map((footerAction) => ({ key: footerAction.name, action: footerAction })),
]);
const primaryLabel = computed(() => (wizard.value ? t('forms.wizard.next') : undefined));
</script>

<template>
    <form class="contents" novalidate @submit.prevent="send">
        <FieldGroup :class="body" :aria-busy="loaded.loading || undefined">
            <RenderHook hook="actionModalContentBefore" />
            <template v-if="loaded.loading">
                <span class="sr-only">{{ t('actions.modal.loading', { label: heading }) }}</span>
                <FormSkeleton
                    v-if="action.modalContent"
                    :components="action.modalContent.components"
                    :columns="action.modalContent.columns"
                    operation="view"
                />
                <FormSkeleton v-if="components.length > 0" :components="components" operation="create" />
            </template>
            <InfolistRenderer
                v-if="action.modalContent && loaded.modal?.content"
                :infolist="action.modalContent"
                :record="loaded.modal.content.values"
                :entry-urls="loaded.modal.content.urls"
            />
            <FormRenderer
                v-if="!loaded.loading"
                :store="store"
                :resource-url="resourceUrl"
                :options-url="url"
                :option-labels="loaded.modal?.optionLabels"
                :columns="{}"
                :files="target && { target }"
            />
            <RenderHook hook="actionModalContentAfter" />
        </FieldGroup>
        <component :is="footer" :class="footerClass">
            <div v-if="wizard && !loaded.loading" ref="wizardFooter" :class="MODAL_FOOTER" />
            <template v-else-if="stacks">
                <CancelButton />
                <FooterAction v-for="each in footerActions" :key="each.name" v-bind="footerControl(each)" />
                <SubmitControl :label="primaryLabel" />
            </template>
            <Toolbar v-else :items="items" :class="cn('w-full', alignmentOf(action).footer)">
                <template #control="{ item }">
                    <FooterAction v-if="item.action" v-bind="footerControl(item.action)" />
                    <CancelButton v-else />
                </template>
                <template #menuItem="{ item }">
                    <DropdownMenuItem
                        v-if="item.action"
                        :disabled="busy || loaded.loading || disabledReason(item.action) !== undefined"
                        @click="(event: MouseEvent) => openFooter(item.action!, event.currentTarget as HTMLElement)"
                    >
                        <ActionIcon :action="item.action" />{{ actionLabel(item.action, t) }}
                    </DropdownMenuItem>
                    <DropdownMenuItem v-else :disabled="processing" @click="() => emit('close', false)">
                        {{ t('actions.cancel') }}
                    </DropdownMenuItem>
                </template>
                <template #primary><SubmitControl :label="primaryLabel" /></template>
            </Toolbar>
        </component>
    </form>
    <ActionModal
        v-if="stacked"
        :key="stacked.opening"
        v-model:open="stackedOpen"
        :action="stacked.action"
        :url="`${url}.${encodeURIComponent(stacked.action.name)}`"
        :name="`${name}.${stacked.action.name}`"
        :resource-url="resourceUrl"
        :slug="slug"
        :uploads="uploads"
        :options="{ only: options.only, key: options.key, onSuccess: succeeded }"
        :parent-input="stacked.input"
        :final-focus="finalFocus"
        @invalid="store.setErrors"
        @closed="stacked = null"
    />
</template>
