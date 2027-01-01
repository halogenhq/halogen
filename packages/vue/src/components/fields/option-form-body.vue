<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// Loaded with the first save that another overtook.
const ConflictDialog = lazyPart(() => import('@/components/form/conflict-dialog.vue'));
</script>

<script setup lang="ts">
import { shownFields, type OptionForm, type SelectOption } from '@halogenhq/core';
import { onMounted, useTemplateRef, watch } from 'vue';
import FileProps from '@/components/files/file-props.vue';
import FormRenderer from '@/components/form/form-renderer.vue';
import { Button } from '@/components/patterns/button';
import { DIALOG_BODY } from '@/components/patterns/responsive-dialog';
import SubmitButton from '@/components/submit-button.vue';
import PartSuspense from '@/components/suspense.vue';
import { DialogFooter } from '@/components/ui/dialog';
import { FieldGroup } from '@/components/ui/field';
import { useTranslator } from '@/lib/i18n';
import { useFormSelector, useFormStore } from '@/lib/use-form-store';

// Keeps the option form's errors off the fields of the page's own form.
const ERROR_BAG = 'optionForm';

// The form and its buttons, on a store that starts from the record to edit, or from `draft` for a create.
const { form, url, draft, heading } = defineProps<{
    form: OptionForm;
    url: string;
    draft?: Record<string, string>;
    // The dialog's heading, where the focus waits for the form.
    heading?: HTMLElement;
}>();
const emit = defineEmits<{ busy: [processing: boolean]; saved: [option: SelectOption]; cancel: [] }>();
const t = useTranslator();
const element = useTemplateRef('element');
const record = form.record ?? undefined;
const operation = record ? 'edit' : 'create';

function filled() {
    if (record || !draft) return undefined;
    const names = new Set(shownFields(form.form.components, operation).map((field) => field.name));
    const kept = Object.entries(draft).filter(([name]) => names.has(name));
    return kept.length > 0 ? Object.fromEntries(kept) : undefined;
}
const starting = filled();
const store = useFormStore(() => ({
    components: form.form.components,
    operation,
    record,
    entryStatesOn: operation,
    draft: starting,
}));
const processing = useFormSelector(store, (state) => state.processing);
const conflicts = useFormSelector(store, (state) => state.conflicts);
watch(processing, (busy) => emit('busy', busy));

onMounted(() => {
    // On a touch screen the keyboard would cover the form before it is read.
    if (document.activeElement !== heading || window.matchMedia('(pointer: coarse)').matches) return;
    const { fields, values } = store.getSnapshot();
    const isEmpty = (value: unknown) => value == null || value === '' || (Array.isArray(value) && !value.length);
    const empty = record ? [] : fields.filter(({ name }) => isEmpty(values[name]));
    for (const { name } of [...empty, ...fields]) {
        const control = element.value?.querySelector<HTMLElement>(`#${CSS.escape(name)}`);
        control?.focus();
        if (control && document.activeElement === control) return;
    }
});

function submit() {
    store.submit(record ? 'patch' : 'post', url, {
        // The page reloads nothing but the errors, and keeps its own form as the user left it.
        only: ['errors'],
        errorBag: ERROR_BAG,
        preserveState: true,
        preserveScroll: true,
        onFlash: (flash) => flash.option && emit('saved', flash.option),
    });
}
</script>

<template>
    <form ref="element" class="contents" novalidate @submit.prevent="submit">
        <FieldGroup :class="DIALOG_BODY">
            <FileProps :value="null">
                <FormRenderer
                    :store="store"
                    :resource-url="form.resourceUrl"
                    :option-labels="form.optionLabels"
                    :columns="form.form.columns"
                    :record-key="form.recordKey ?? undefined"
                    :files="{
                        target: { resource: form.resource, record: form.recordKey ?? undefined },
                        urls: form.fileUrls,
                        downloadUrls: form.downloadUrls,
                        details: form.fileDetails,
                    }"
                />
            </FileProps>
        </FieldGroup>
        <DialogFooter>
            <Button type="button" variant="outline" :disabled="processing" @click="emit('cancel')">
                {{ t('actions.cancel') }}
            </Button>
            <SubmitButton :pending="processing">
                {{ t(record ? 'resources.form.save' : 'resources.form.create') }}
            </SubmitButton>
        </DialogFooter>
        <PartSuspense v-if="conflicts.length > 0">
            <ConflictDialog
                :conflicts="conflicts"
                @resolve="store.resolveConflicts"
                @dismiss="store.dismissConflicts"
            />
        </PartSuspense>
    </form>
</template>
