<script setup lang="ts">
import { modalWidth, type OptionForm, type SelectOption } from '@halogenhq/core';
import { ref, useTemplateRef, type ComponentPublicInstance } from 'vue';
import OptionFormBody from '@/components/fields/option-form-body.vue';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { elementOf } from '@/lib/element-of';
import { useJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';

// The related resource's form, loaded from the select's option-form endpoint, on a store of its own. A save writes the
// record through the related resource and comes back with its errors in their own bag, or with the saved record's
// option flashed as `option`, which `saved` carries as the modal closes.
const { url } = defineProps<{
    // The select's endpoint, with the chosen record's key for an edit.
    url: string;
    // The modal's title until its form loads.
    title: string;
    // What a create starts with, of the fields the form has, such as the name the user searched for.
    draft?: Record<string, string>;
}>();
const emit = defineEmits<{
    saved: [option: SelectOption];
    // Once the modal's closing animation has ended.
    closed: [];
}>();
const t = useTranslator();
const open = ref(true);
const busy = ref(false);
const { data: form, error } = useJson<OptionForm>(() => url);
const named = useTemplateRef<ComponentPublicInstance>('named');
const heading = () => elementOf(named.value) ?? undefined;

// A dialog renders in place, so the page's form would hold this one's form: the body holds it instead.
const body = document.body;

function onSaved(option: SelectOption) {
    emit('saved', option);
    open.value = false;
}
</script>

<template>
    <ResponsiveDialog
        :container="body"
        :open="open"
        @open-change="(next: boolean) => busy || (open = next)"
        @open-change-complete="(next: boolean) => next || emit('closed')"
    >
        <ResponsiveDialogContent
            :class="cn('@container', modalWidth(null, '2xl'))"
            :initial-focus="() => heading() ?? null"
        >
            <DialogHeader class="pe-8">
                <DialogTitle ref="named" :tabindex="-1" class="outline-none">
                    {{ form?.heading ?? title }}
                </DialogTitle>
            </DialogHeader>
            <OptionFormBody
                v-if="form"
                :form="form"
                :url="url"
                :draft="draft"
                :heading="heading()"
                @busy="(processing) => (busy = processing)"
                @saved="onSaved"
                @cancel="open = false"
            />
            <p v-else-if="error" role="alert" class="text-sm text-destructive">
                {{ t('forms.fields.select.option_form_failed') }}
            </p>
            <Skeleton v-else class="h-24 w-full" />
        </ResponsiveDialogContent>
    </ResponsiveDialog>
</template>
