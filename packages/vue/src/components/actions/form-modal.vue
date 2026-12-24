<script setup lang="ts">
import { focusFirstEmpty, modalWidth, shownFields } from '@halogenhq/core';
import { modalText } from '@halogenhq/core/action-items';
import { computed, ref, useTemplateRef } from 'vue';
import type { ModalEmits, ModalProps } from '@/components/actions/action-modal';
import { alignmentOf, DescriptionSkeleton, ModalIcon } from '@/components/actions/action-modal-header';
import {
    DIALOG_BODY,
    PHONE_FOOTER,
    ResponsiveDialog,
    ResponsiveDialogContent,
    SHEET_BODY,
} from '@/components/patterns/responsive-dialog';
import SheetContent from '@/components/patterns/sheet.vue';
import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Sheet, SheetDescription, SheetFooter, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import { cn } from '@/lib/cn';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { useIsBelow } from '@/lib/use-breakpoint';
import DiscardDialog from './discard-dialog.vue';
import FormModalForm from './form-modal-form.vue';

defineOptions({ inheritAttrs: false });

// The focus starts on the heading, so that the user reads what the modal is for before its first field, unless a field
// asks for it; a modal without a field to fill confirms as a confirmation does.
const props = defineProps<ModalProps>();
const emit = defineEmits<ModalEmits>();
const t = useTranslator();
const panel = usePanel();
const narrow = useIsBelow('sm');
const form = useTemplateRef('form');
const headingRef = useTemplateRef('headingRef');
const asking = ref(false);
const text = computed(() => modalText(props.action, props.options, t, props.loaded.modal));
const waits = computed(() => props.action.recordModal === true && props.loaded.loading);
const alignment = computed(() => alignmentOf(props.action));
const fields = computed(() => shownFields(props.action.schema ?? [], 'create'));
const confirms = computed(() => fields.value.length === 0 && props.action.color !== 'danger');

const heading = () => elementOf(headingRef.value);
const submitButton = () => form.value?.submitButton() ?? null;
const initialFocus = () => {
    const autofocus = fields.value.find((field) => field.autofocus)?.name;
    return (
        (autofocus ? document.getElementById(autofocus) : null) ??
        (confirms.value && !props.loaded.loading ? submitButton() : null) ??
        heading()
    );
};

// A modal that loads the record opens on its heading, and moves on once the record is there, unless the user did. The
// form that arrives takes the place of the one that waited, with the button that held the focus.
const waited = props.loaded.loading;
function focusLoaded() {
    if (!waited) return;
    const { activeElement } = document;
    if (activeElement !== heading() && activeElement !== document.body) return;
    if (confirms.value) submitButton()?.focus();
    else if (!focusFirstEmpty(form.value?.store ?? null)) heading()?.focus();
}

function close(next: boolean) {
    if (!next && !panel.value.withoutUnsavedChangesAlerts && form.value?.store.getSnapshot().isDirty) {
        asking.value = true;
    } else {
        emit('update:open', next);
    }
}

function discard() {
    asking.value = false;
    emit('update:open', false);
}

const root = computed(() => ({
    open: props.open,
    'onUpdate:open': close,
    onOpenChangeComplete: (next: boolean) => {
        if (!next) emit('closed');
    },
    closeOnOutsidePress: props.action.withoutClosingByClickingAway !== true,
}));
const content = computed(() => ({
    ...props,
    heading: text.value.heading,
    submit: text.value.submit,
    onShown: focusLoaded,
    onClose: close,
    'onUpdate:open': (next: boolean) => emit('update:open', next),
}));
const sideOf = () => (document.documentElement.dir === 'rtl' ? 'left' : 'right');
</script>

<template>
    <Sheet v-if="action.slideOver" v-bind="root">
        <SheetContent
            :side="sideOf()"
            :class="cn('@container', modalWidth(action.modalWidth, 'md'))"
            :initial-focus="initialFocus"
            :final-focus="finalFocus"
        >
            <SheetHeader :class="cn('pe-12', alignment.header)">
                <SheetTitle ref="headingRef" :tabindex="-1" class="leading-snug outline-none">
                    <ModalIcon :action="action" />{{ text.heading }}
                </SheetTitle>
                <SheetDescription v-if="text.description">{{ text.description }}</SheetDescription>
                <DescriptionSkeleton v-else-if="waits" />
            </SheetHeader>
            <!-- Its store starts from what the server answers. -->
            <FormModalForm
                ref="form"
                :key="loaded.loading ? 'loading' : 'loaded'"
                v-bind="content"
                :body="SHEET_BODY"
                :footer="SheetFooter"
            />
            <DiscardDialog :open="asking" @keep="asking = false" @discard="discard" />
        </SheetContent>
    </Sheet>
    <ResponsiveDialog v-else v-bind="root">
        <ResponsiveDialogContent
            :class="cn('@container', modalWidth(action.modalWidth, '2xl'))"
            :initial-focus="initialFocus"
            :final-focus="finalFocus"
        >
            <DialogHeader :class="cn('pe-8', alignment.header)">
                <DialogTitle ref="headingRef" :tabindex="-1" class="leading-snug outline-none">
                    <ModalIcon :action="action" />{{ text.heading }}
                </DialogTitle>
                <DialogDescription v-if="text.description">{{ text.description }}</DialogDescription>
                <DescriptionSkeleton v-else-if="waits" />
            </DialogHeader>
            <FormModalForm
                ref="form"
                :key="loaded.loading ? 'loading' : 'loaded'"
                v-bind="content"
                :body="DIALOG_BODY"
                :footer="DialogFooter"
                :footer-class="PHONE_FOOTER"
                :stacks="narrow"
            />
            <DiscardDialog :open="asking" @keep="asking = false" @discard="discard" />
        </ResponsiveDialogContent>
    </ResponsiveDialog>
</template>
