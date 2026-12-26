<script setup lang="ts">
import { focusFirstEmpty, modalWidth, recordTitle } from '@halogenhq/core';
import { recordHeading } from '@halogenhq/core/action-items';
import { computed, ref, useTemplateRef, watch } from 'vue';
import DiscardDialog from '@/components/actions/discard-dialog.vue';
import RecordViewBody from '@/components/actions/record-view-body.vue';
import {
    DIALOG_BODY,
    PHONE_FOOTER,
    ResponsiveDialog,
    ResponsiveDialogContent,
    SHEET_BODY,
} from '@/components/patterns/responsive-dialog';
import { Button } from '@/components/patterns/button';
import SheetContent from '@/components/patterns/sheet.vue';
import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Sheet, SheetDescription, SheetFooter, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import { cn } from '@/lib/cn';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import ManagerForm from './manager-form.vue';
import type { ManagerModalProps } from './props';

// The modal stays open with the fields' errors when the save fails, and a save that another overtook asks which values
// to keep, as the edit page does.
const { action, readOnly = false, view, finalFocus, ...props } = defineProps<ManagerModalProps>();
const emit = defineEmits<{
    // Once the modal's closing animation has ended.
    closed: [];
}>();

const t = useTranslator();
const panel = usePanel();
const form = useTemplateRef('form');
const headingRef = useTemplateRef('headingRef');
const isOpen = ref(true);
const asking = ref(false);
// Each "Create and add another" starts the form over in the same modal.
const round = ref(0);
// A form that failed to load keeps its skeleton as the modal closes.
const loading = computed(() => props.status !== undefined);
const showsEntries = computed(
    () => view !== undefined || (readOnly && loading.value && props.resource.form.components.length === 0),
);
const title = computed(() => {
    const { resource, record } = props;
    const name = view ? recordTitle(view.resource, view.record) : record && recordTitle(resource, record);
    return (
        (action && recordHeading(action, t, name, resource.modelLabel)) ??
        (name === undefined
            ? t('resources.pages.create.title', { label: resource.modelLabel })
            : t(readOnly ? 'resources.pages.view.title' : 'resources.pages.edit.title', { title: name }))
    );
});

const heading = () => elementOf(headingRef.value);
// The focus waits on the heading for the record, then goes to the first empty field. The buttons that waited leave with
// the focus that one of them held.
watch(
    loading,
    (waits) => {
        if (waits) return;
        const { activeElement } = document;
        if (activeElement !== heading() && activeElement !== document.body) return;
        if (readOnly || !focusFirstEmpty(form.value?.store ?? null)) heading()?.focus();
    },
    { flush: 'post' },
);

// The modal stays open while a save runs.
function change(next: boolean) {
    const now = form.value?.store.getSnapshot();
    if (now?.processing) return;
    if (!next && !panel.value.withoutUnsavedChangesAlerts && now?.isDirty) asking.value = true;
    else isOpen.value = next;
}
function discard() {
    asking.value = false;
    isOpen.value = false;
}

const root = computed(() => ({
    open: isOpen.value && props.status !== 'failed',
    'onUpdate:open': change,
    onOpenChangeComplete: (next: boolean) => {
        if (!next) emit('closed');
    },
}));
const content = computed(() => ({
    ...props,
    title: title.value,
    readOnly: readOnly || props.lockedForm !== undefined,
    submit: action?.modalSubmitActionLabel,
    onSaved: (another: boolean) => {
        if (another) round.value += 1;
        else isOpen.value = false;
    },
    onCancel: () => change(false),
}));
const initialFocus = computed(() => (loading.value ? heading : undefined));
const sideOf = () => (document.documentElement.dir === 'rtl' ? 'left' : 'right');
</script>

<template>
    <Sheet v-if="action?.slideOver" v-bind="root">
        <SheetContent
            :side="sideOf()"
            :class="cn(showsEntries && '@container', modalWidth(action.modalWidth, 'md'))"
            :initial-focus="initialFocus"
            :final-focus="finalFocus"
        >
            <SheetHeader class="pe-12">
                <SheetTitle ref="headingRef" :tabindex="-1" class="outline-none">{{ title }}</SheetTitle>
                <SheetDescription v-if="action.modalDescription">{{ action.modalDescription }}</SheetDescription>
            </SheetHeader>
            <template v-if="showsEntries">
                <RecordViewBody :view="view" :heading="title" :class="SHEET_BODY" />
                <SheetFooter class="flex-col-reverse sm:flex-row sm:flex-wrap sm:justify-end">
                    <Button type="button" variant="outline" @click="change(false)">
                        {{ t('relation_managers.close') }}
                    </Button>
                </SheetFooter>
            </template>
            <ManagerForm
                v-else
                ref="form"
                :key="loading ? 'loading' : round"
                v-bind="content"
                :body="SHEET_BODY"
                :footer="SheetFooter"
                footer-class="flex-col-reverse sm:flex-row sm:flex-wrap sm:justify-end"
            />
            <DiscardDialog :open="asking" @keep="asking = false" @discard="discard" />
        </SheetContent>
    </Sheet>
    <ResponsiveDialog v-else v-bind="root">
        <ResponsiveDialogContent
            :class="cn(showsEntries && '@container', modalWidth(action?.modalWidth ?? resource.form.maxWidth, '2xl'))"
            :initial-focus="initialFocus"
            :final-focus="finalFocus"
        >
            <DialogHeader class="pe-8">
                <DialogTitle ref="headingRef" :tabindex="-1" class="leading-snug outline-none">{{ title }}</DialogTitle>
                <DialogDescription v-if="action?.modalDescription">{{ action.modalDescription }}</DialogDescription>
            </DialogHeader>
            <template v-if="showsEntries">
                <RecordViewBody :view="view" :heading="title" :class="DIALOG_BODY" />
                <DialogFooter :class="PHONE_FOOTER">
                    <Button type="button" variant="outline" @click="change(false)">
                        {{ t('relation_managers.close') }}
                    </Button>
                </DialogFooter>
            </template>
            <ManagerForm
                v-else
                ref="form"
                :key="loading ? 'loading' : round"
                v-bind="content"
                :body="DIALOG_BODY"
                :footer="DialogFooter"
                :footer-class="PHONE_FOOTER"
            />
            <DiscardDialog :open="asking" @keep="asking = false" @discard="discard" />
        </ResponsiveDialogContent>
    </ResponsiveDialog>
</template>
