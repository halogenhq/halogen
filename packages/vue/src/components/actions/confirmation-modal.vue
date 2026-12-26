<script setup lang="ts">
import { colorClass, modalWidth } from '@halogenhq/core';
import { modalText } from '@halogenhq/core/action-items';
import { postRun } from '@halogenhq/core/action-run';
import { isTypedCount } from '@halogenhq/core/table';
import { computed, ref, useId, useTemplateRef } from 'vue';
import type { ModalEmits, ModalProps } from '@/components/actions/action-modal';
import { alignmentOf, DescriptionSkeleton, ModalIcon, optimistically } from '@/components/actions/action-modal-header';
import { AlertDialogAction, AlertDialogCancel, AlertDialogContent } from '@/components/patterns/alert-dialog';
import {
    AlertDialog,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Field, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { elementOf } from '@/lib/element-of';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

defineOptions({ inheritAttrs: false });

// The focus starts on Cancel for a danger action, so that Enter never deletes what the user hasn't read yet.
const { action, url, slug, options, loaded, open, finalFocus } = defineProps<ModalProps>();
const emit = defineEmits<ModalEmits>();
const t = useTranslator();
const locale = useFormattingLocale();
const processing = ref(false);
const typed = ref('');
const cancel = useTemplateRef('cancel');
const submit = useTemplateRef('submit');
const headingId = useId();
const typedId = useId();
const text = computed(() => modalText(action, options, t, loaded.modal));
const alignment = computed(() => alignmentOf(action));
const isCounted = computed(
    () => options.countToType === undefined || isTypedCount(typed.value, options.countToType, locale.value),
);
const initialFocus = () => elementOf(action.color === 'danger' ? cancel.value : submit.value);
const close = () => emit('update:open', false);

function run() {
    if (options.optimistic) return optimistically({ action, url, slug, options, loaded }, close, t);
    const { onSuccess } = options;
    postRun(
        action,
        url,
        { slug, t, notify: toast },
        {
            ...options,
            onSuccess: () => {
                close();
                onSuccess?.();
            },
        },
        { onProcessing: (running) => (processing.value = running), signal: loaded.signal },
    );
}

function completed(next: boolean) {
    if (next) return;
    typed.value = '';
    emit('closed');
}
</script>

<template>
    <AlertDialog
        :open="open"
        @update:open="(next: boolean) => !processing && emit('update:open', next)"
        @open-change-complete="completed"
    >
        <AlertDialogContent
            :class="modalWidth(action.modalWidth, 'md')"
            :initial-focus="initialFocus"
            :final-focus="finalFocus"
            v-bind="text.description ? {} : { 'aria-describedby': headingId }"
        >
            <AlertDialogHeader :class="alignment.header">
                <AlertDialogTitle :id="headingId" class="leading-snug">
                    <ModalIcon :action="action" />{{ text.heading }}
                </AlertDialogTitle>
                <AlertDialogDescription v-if="text.description">{{ text.description }}</AlertDialogDescription>
                <DescriptionSkeleton v-else-if="loaded.loading" />
            </AlertDialogHeader>
            <form v-if="options.countToType !== undefined" @submit.prevent="isCounted && !processing && run()">
                <Field>
                    <FieldLabel :for="typedId">
                        {{
                            t('table.bulk_delete.type_count', {
                                number: new Intl.NumberFormat(locale).format(options.countToType),
                            })
                        }}
                    </FieldLabel>
                    <Input :id="typedId" v-model:value="typed" class="h-8" inputmode="numeric" autocomplete="off" />
                </Field>
            </form>
            <AlertDialogFooter :class="alignment.footer">
                <AlertDialogCancel ref="cancel" :disabled="processing">{{ t('actions.cancel') }}</AlertDialogCancel>
                <AlertDialogAction
                    ref="submit"
                    :class="action.color ? colorClass(action.color, 'solid') : undefined"
                    :pending="processing || loaded.loading"
                    :disabled="!isCounted"
                    @click="() => run()"
                >
                    {{ text.submit }}
                </AlertDialogAction>
            </AlertDialogFooter>
        </AlertDialogContent>
    </AlertDialog>
</template>
