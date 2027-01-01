<script lang="ts">
import { chunks } from '@/components/actions/action-chunks';
import { lazyPart } from '@/lib/lazy';

const TransferOptions = lazyPart(chunks.transferOptions);

// CSV files and Excel workbooks.
const ACCEPT = '.csv,.txt,text/csv,.xlsx,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet';
</script>

<script setup lang="ts">
import { errorsUnder, resourceCacheTag, type Action, type FormStore, type Importer } from '@halogenhq/core';
import { recordHeading } from '@halogenhq/core/action-items';
import { guessHeader, IMPORT_HEADER_BYTES, importHeaders, importMapping, isWorkbook } from '@halogenhq/core/import';
import { router } from '@inertiajs/vue3';
import { DownloadIcon } from '@lucide/vue';
import { computed, ref, shallowRef, useId } from 'vue';
import FileDropZone from '@/components/fields/file-drop-zone.vue';
import { Button } from '@/components/patterns/button';
import DescriptionList from '@/components/patterns/description-list.vue';
import { DIALOG_BODY, ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import PartSuspense from '@/components/suspense.vue';
import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import {
    Field,
    FieldDescription,
    FieldError,
    FieldGroup,
    FieldLabel,
    FieldLegend,
    FieldSet,
} from '@/components/ui/field';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

// The dialog reads a CSV file's header row, and the server a workbook's, by the same rules. The server reads the file
// again and checks it before any row is written, then writes the rows over a queue batch.
const { importer, url, slug } = defineProps<{
    // Its modal's words show in place of the dialog's own.
    action: Action;
    importer: Importer;
    // The import's example file is under it too.
    url: string;
    // Under which the options' fields find what they show.
    resourceUrl: string;
    // An import invalidates the resource's cached pages.
    slug: string;
    // Plural, for the heading.
    label: string;
}>();
const open = defineModel<boolean>('open', { required: true });

const t = useTranslator();
const locale = useFormattingLocale();
const id = useId();
const file = shallowRef<File | null>(null);
const headers = ref<string[]>([]);
const picked = ref<Record<string, string>>({});
const errors = ref<Record<string, string>>({});
const processing = ref(false);
// None until the options' fields show. The next import's start from their defaults again.
const options = shallowRef<FormStore>();
const started = ref(0);

async function choose(chosen: File | null) {
    file.value = chosen;
    errors.value = {};
    picked.value = {};
    const isCsv = chosen && !isWorkbook(chosen.name);
    const start = isCsv ? new Uint8Array(await chosen.slice(0, IMPORT_HEADER_BYTES).arrayBuffer()) : undefined;
    headers.value = start ? importHeaders(start, importer) : [];
}

function change(next: boolean) {
    if (!processing.value) open.value = next;
}

const submit = () =>
    router.post(
        url,
        {
            file: file.value,
            mapping: importMapping(importer, headers.value, picked.value),
            // As JSON, since a form's body sends each value as text.
            ...(options.value && { options: JSON.stringify(options.value.getSnapshot().submitted) }),
        },
        {
            forceFormData: true,
            preserveScroll: true,
            invalidateCacheTags: resourceCacheTag(slug),
            onStart: () => (processing.value = true),
            onFinish: () => (processing.value = false),
            onError: (failed) => {
                errors.value = failed;
                options.value?.setErrors(errorsUnder(failed, 'options'));
            },
            onSuccess: () => {
                open.value = false;
                file.value = null;
                headers.value = [];
                picked.value = {};
                started.value++;
            },
        },
    );

const items = computed(() => [
    { value: '', label: t('imports.dialog.skip') },
    ...headers.value.map((header) => ({ value: header, label: header })),
]);
// Without a header row to pick from, a column's missing header is an error of the file.
const fileErrors = computed(() =>
    [
        errors.value.file,
        ...(headers.value.length > 0 ? [] : importer.columns.map((column) => errors.value[`mapping.${column.name}`])),
    ].filter(Boolean),
);
const hint = computed(() =>
    file.value && isWorkbook(file.value.name)
        ? t('imports.dialog.workbook')
        : t('imports.dropzone.hint', { max: new Intl.NumberFormat(locale.value).format(importer.maxRows) }),
);
const expected = computed(() =>
    importer.columns.map((column) => ({
        key: column.name,
        label: column.label,
        value: [
            t(column.requiredMapping ? 'imports.columns.required' : 'imports.columns.optional'),
            column.example && t('imports.columns.example', { example: column.example }),
        ]
            .filter(Boolean)
            .join(' · '),
    })),
);
</script>

<template>
    <ResponsiveDialog :open="open" @update:open="change">
        <ResponsiveDialogContent class="sm:max-w-lg!">
            <DialogHeader>
                <DialogTitle>{{ recordHeading(action, t) ?? t('imports.dialog.heading', { label }) }}</DialogTitle>
                <DialogDescription v-if="action.modalDescription">{{ action.modalDescription }}</DialogDescription>
            </DialogHeader>
            <FieldGroup :class="DIALOG_BODY">
                <Field :data-invalid="fileErrors.length > 0 || undefined">
                    <FieldLabel :for="`${id}-file`">{{ t('imports.dialog.file') }}</FieldLabel>
                    <FileDropZone
                        :id="`${id}-file`"
                        :label="t('imports.dialog.file')"
                        :multiple="false"
                        :accept="ACCEPT"
                        :room="1"
                        :replacing="file !== null"
                        :invalid="fileErrors.length > 0"
                        :aria-described-by="`${id}-file-hint`"
                        @files="(files) => choose(files[0] ?? null)"
                    >
                        <template v-if="file" #default>
                            <span class="min-w-0 truncate font-medium text-foreground">{{ file.name }}</span>
                        </template>
                    </FileDropZone>
                    <FieldDescription :id="`${id}-file-hint`">{{ hint }}</FieldDescription>
                    <FieldError :errors="fileErrors.map((message) => ({ message }))" />
                </Field>
                <FieldSet v-if="headers.length === 0">
                    <FieldLegend variant="label">{{ t('imports.columns.expected') }}</FieldLegend>
                    <DescriptionList :items="expected" />
                </FieldSet>
                <FieldSet v-else>
                    <FieldLegend variant="label">{{ t('imports.dialog.columns') }}</FieldLegend>
                    <Field
                        v-for="column in importer.columns"
                        :key="column.name"
                        orientation="horizontal"
                        :data-invalid="!!errors[`mapping.${column.name}`] || undefined"
                    >
                        <!-- Half the row each, so that the selects line up whatever their labels. The horizontal field
                            grows its label from its content, which `flex-1!` outranks. -->
                        <FieldLabel :for="`${id}-${column.name}`" class="min-w-0 flex-1! font-normal wrap-break-word">
                            {{ column.label }}
                            <span v-if="column.requiredMapping" aria-hidden="true" class="text-destructive">{{
                                '*'
                            }}</span>
                        </FieldLabel>
                        <div class="flex min-w-0 flex-1 flex-col gap-1">
                            <Select
                                :items="items"
                                :value="picked[column.name] ?? guessHeader(column, headers) ?? ''"
                                @value-change="(value) => (picked = { ...picked, [column.name]: value ?? '' })"
                            >
                                <SelectTrigger
                                    :id="`${id}-${column.name}`"
                                    :aria-invalid="!!errors[`mapping.${column.name}`] || undefined"
                                    class="w-full"
                                >
                                    <SelectValue />
                                </SelectTrigger>
                                <SelectContent>
                                    <SelectGroup>
                                        <SelectItem v-for="item in items" :key="item.value" :value="item.value">
                                            {{ item.label }}
                                        </SelectItem>
                                    </SelectGroup>
                                </SelectContent>
                            </Select>
                            <FieldError>{{ errors[`mapping.${column.name}`] }}</FieldError>
                        </div>
                    </Field>
                </FieldSet>
                <PartSuspense v-if="importer.options">
                    <TransferOptions
                        :key="started"
                        :components="importer.options"
                        :option-labels="importer.optionLabels"
                        :url="url"
                        :resource-url="resourceUrl"
                        @store="(store) => (options = store)"
                    />
                </PartSuspense>
            </FieldGroup>
            <DialogFooter>
                <Button variant="ghost" class="sm:me-auto">
                    <template #render="{ props, children }">
                        <a :href="`${url}/example`" download v-bind="props"><component :is="children" /></a>
                    </template>
                    <DownloadIcon aria-hidden="true" />
                    {{ t('imports.dialog.example') }}
                </Button>
                <Button variant="outline" :disabled="processing" @click="open = false">{{
                    t('actions.cancel')
                }}</Button>
                <Button :pending="processing" :disabled="!file || (!!importer.options && !options)" @click="submit">
                    {{ action.modalSubmitActionLabel ?? t('imports.dialog.submit') }}
                </Button>
            </DialogFooter>
        </ResponsiveDialogContent>
    </ResponsiveDialog>
</template>
