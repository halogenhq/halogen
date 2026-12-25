<script setup lang="ts">
import { isBlankText, type SavedViewWrite } from '@halogenhq/core';
import type { SavedViewErrors, SavedViewNaming } from '@halogenhq/core/table';
import { computed, ref, useId } from 'vue';
import { Button } from '@/components/patterns/button';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import SubmitButton from '@/components/submit-button.vue';
import { Checkbox } from '@/components/ui/checkbox';
import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Field, FieldContent, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useTranslator } from '@/lib/i18n';
import { useIsVisiting } from '@/lib/writes';

// As the server validates it.
const MAX_NAME_LENGTH = 255;

const {
    naming,
    canShare,
    submit: send,
} = defineProps<{
    naming: SavedViewNaming;
    canShare: boolean;
    submit: (body: SavedViewWrite) => Promise<SavedViewErrors>;
}>();
const emit = defineEmits<{ closed: [] }>();
const t = useTranslator();
const id = useId();
const visiting = useIsVisiting();
const open = ref(true);
const name = ref(naming.kind === 'save' ? '' : naming.view.name);
const isDefault = ref(false);
const shared = ref(false);
const errors = ref<Record<string, string>>({});
const processing = ref(false);
const renaming = computed(() => naming.kind === 'rename');
const heading = computed(() =>
    naming.kind === 'save'
        ? t('table.views.dialog.save')
        : t(renaming.value ? 'table.views.dialog.rename' : 'table.views.dialog.copy', { name: naming.view.name }),
);

async function submit() {
    if (isBlankText(name.value) || visiting.value || processing.value) return;
    processing.value = true;
    const failed = await send(
        renaming.value
            ? { name: name.value }
            : { name: name.value, isDefault: isDefault.value, shared: canShare && shared.value },
    );
    processing.value = false;
    if (failed) errors.value = failed;
    else open.value = false;
}
</script>

<template>
    <ResponsiveDialog
        :open="open"
        @update:open="(next: boolean) => !processing && (open = next)"
        @open-change-complete="(next: boolean) => !next && emit('closed')"
    >
        <ResponsiveDialogContent class="sm:max-w-md!">
            <form class="contents" @submit.prevent="submit">
                <DialogHeader>
                    <DialogTitle>{{ heading }}</DialogTitle>
                    <DialogDescription v-if="!renaming">{{ t('table.views.dialog.description') }}</DialogDescription>
                </DialogHeader>
                <FieldGroup>
                    <Field :data-invalid="!!errors.name || undefined">
                        <FieldLabel :for="`${id}-name`">{{ t('table.views.dialog.name') }}</FieldLabel>
                        <Input
                            :id="`${id}-name`"
                            v-model="name"
                            :maxlength="MAX_NAME_LENGTH"
                            required
                            autocomplete="off"
                            :aria-invalid="!!errors.name || undefined"
                        />
                        <FieldError v-if="errors.name">{{ errors.name }}</FieldError>
                    </Field>
                    <Field v-if="!renaming" orientation="horizontal" class="choice-row">
                        <Checkbox
                            :id="`${id}-default`"
                            :checked="isDefault"
                            @update:checked="(on: unknown) => (isDefault = on === true)"
                        />
                        <FieldContent>
                            <FieldLabel :for="`${id}-default`" class="font-normal">{{
                                t('table.views.dialog.default')
                            }}</FieldLabel>
                        </FieldContent>
                    </Field>
                    <Field v-if="!renaming && canShare" orientation="horizontal" class="choice-row">
                        <Checkbox
                            :id="`${id}-shared`"
                            :checked="shared"
                            @update:checked="(on: unknown) => (shared = on === true)"
                        />
                        <FieldContent>
                            <FieldLabel :for="`${id}-shared`" class="font-normal">{{
                                t('table.views.dialog.share')
                            }}</FieldLabel>
                        </FieldContent>
                    </Field>
                </FieldGroup>
                <DialogFooter>
                    <Button type="button" variant="outline" :disabled="processing" @click="open = false">
                        {{ t('actions.cancel') }}
                    </Button>
                    <SubmitButton :pending="processing" :disabled="isBlankText(name) || visiting">
                        {{ t('table.views.dialog.submit') }}
                    </SubmitButton>
                </DialogFooter>
            </form>
        </ResponsiveDialogContent>
    </ResponsiveDialog>
</template>
