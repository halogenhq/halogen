<script setup lang="ts">
import { modalWidth, recordTitle, type RecordView as View } from '@halogenhq/core';
import { computed, useTemplateRef } from 'vue';
import { recordHeading } from '@/components/actions/builtin-actions';
import type { ViewModalProps } from '@/components/actions/view-modal.vue';
import {
    DIALOG_BODY,
    ResponsiveDialog,
    ResponsiveDialogContent,
    SHEET_BODY,
} from '@/components/patterns/responsive-dialog';
import SheetContent from '@/components/patterns/sheet.vue';
import { DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Sheet, SheetDescription, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import { cn } from '@/lib/cn';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import RecordViewBody from './record-view-body.vue';

// A dialog from `sm` up and a bottom sheet below it, or the action's slide-over.
const { view, record, action, open, finalFocus } = defineProps<{
    // Without it, the record is still loading.
    view?: View;
    record?: ViewModalProps['record'];
    action?: ViewModalProps['action'];
    open: boolean;
    finalFocus: ViewModalProps['finalFocus'];
}>();
const emit = defineEmits<{ 'update:open': [open: boolean]; closed: [] }>();
const t = useTranslator();

const root = computed(() => ({
    open,
    'onUpdate:open': (next: boolean) => emit('update:open', next),
    onOpenChangeComplete: (next: boolean) => {
        if (!next) emit('closed');
    },
}));
const headingRef = useTemplateRef('headingRef');
const initialFocus = () => elementOf(headingRef.value);
const heading = computed(() => {
    const title = view ? recordTitle(view.resource, view.record) : record;
    return (
        (action && recordHeading(action, t, title)) ??
        (title === undefined ? t('resources.pages.view.breadcrumb') : t('resources.pages.view.title', { title }))
    );
});
const sideOf = () => (document.documentElement.dir === 'rtl' ? 'left' : 'right');
</script>

<template>
    <Sheet v-if="action?.slideOver" v-bind="root">
        <SheetContent
            :side="sideOf()"
            :class="cn('@container', modalWidth(action.modalWidth, 'md'))"
            :initial-focus="initialFocus"
            :final-focus="finalFocus"
        >
            <SheetHeader class="pe-12">
                <SheetTitle ref="headingRef" :tabindex="-1" class="outline-none">{{ heading }}</SheetTitle>
                <SheetDescription v-if="action.modalDescription">{{ action.modalDescription }}</SheetDescription>
            </SheetHeader>
            <RecordViewBody :view="view" :heading="heading" :class="SHEET_BODY" />
        </SheetContent>
    </Sheet>
    <ResponsiveDialog v-else v-bind="root">
        <ResponsiveDialogContent
            :class="cn('@container', modalWidth(action?.modalWidth, '2xl'))"
            :initial-focus="initialFocus"
            :final-focus="finalFocus"
        >
            <DialogHeader class="pe-8">
                <DialogTitle ref="headingRef" :tabindex="-1" class="leading-snug outline-none">
                    {{ heading }}
                </DialogTitle>
                <DialogDescription v-if="action?.modalDescription">{{ action.modalDescription }}</DialogDescription>
            </DialogHeader>
            <RecordViewBody :view="view" :heading="heading" :class="DIALOG_BODY" />
        </ResponsiveDialogContent>
    </ResponsiveDialog>
</template>
