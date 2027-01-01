<script lang="ts">
import { chunks } from '@/components/actions/action-chunks';
import { lazyPart } from '@/lib/lazy';

const TransferOptions = lazyPart(chunks.transferOptions);

// An export holds every matching record, whatever the page.
const PAGING = ['page', 'per_page', 'cursor', 'total'];

// The server names any other kind of file.
const FORMATS: Record<string, string> = { csv: 'CSV', xlsx: 'Excel (XLSX)' };
</script>

<script setup lang="ts">
import {
    errorsUnder,
    type Action,
    type Exporter,
    type ExportFormat,
    type FormStore,
    type Records,
    type Resource,
} from '@halogenhq/core';
import { recordHeading } from '@halogenhq/core/action-items';
import { recordsTotal } from '@halogenhq/core/table';
import { router, usePage } from '@inertiajs/vue3';
import { computed, ref, shallowRef, useId } from 'vue';
import { Button } from '@/components/patterns/button';
import { DIALOG_BODY, ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import PartSuspense from '@/components/suspense.vue';
import { Checkbox } from '@/components/ui/checkbox';
import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Field, FieldContent, FieldError, FieldGroup, FieldLabel, FieldLegend, FieldSet } from '@/components/ui/field';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

// A file that streams downloads at once, through the one-time link that the server answers with. A queued one sends a
// notification once it is written, which the server's toast says.
const { action, exporter, url, keys, except, count } = defineProps<{
    // Its modal's words show in place of the dialog's own.
    action: Action;
    exporter: Exporter;
    url: string;
    // Under which the options' fields find what they show.
    resourceUrl: string;
    // Plural, for the heading.
    label: string;
    // The selected records, or none for every matching record.
    keys?: string[];
    // Those deselected after selecting every matching record.
    except?: string[];
    // The selection's, or none for the list's own total.
    count?: number;
}>();
const open = defineModel<boolean>('open', { required: true });

const t = useTranslator();
const id = useId();
const page = usePage<{ records?: Records; resource?: Resource }>();
const columns = ref(exporter.columns.filter((column) => column.selected).map((column) => column.name));
const format = ref<ExportFormat>(exporter.formats[0] ?? 'csv');
const errors = ref<Record<string, string>>({});
const processing = ref(false);
// None until the options' fields show.
const options = shallowRef<FormStore>();

const rows = computed(() => {
    const { records, resource } = page.props;
    return count ?? (records ? recordsTotal(records, resource?.table.countLimit) : null);
});
const description = computed(
    () => action.modalDescription ?? (rows.value === null ? null : t('exports.dialog.rows', { count: rows.value })),
);

// The file keeps the export's order of its columns, whatever order the user checks them in.
function check(name: string, on: boolean) {
    columns.value = exporter.columns
        .map((column) => column.name)
        .filter((column) => (column === name ? on : columns.value.includes(column)));
}

function change(next: boolean) {
    if (!processing.value) open.value = next;
}

function submit() {
    const query = new URL(page.url, window.location.origin).searchParams;
    for (const name of PAGING) query.delete(name);
    let answered = false;
    router.post(
        url,
        {
            query: query.toString(),
            columns: columns.value,
            format: format.value,
            ...(keys && { keys }),
            ...(except?.length && { except }),
            ...(options.value && { options: options.value.getSnapshot().submitted }),
        },
        {
            preserveScroll: true,
            preserveState: true,
            onStart: () => (processing.value = true),
            onError: (failed) => {
                answered = true;
                errors.value = failed;
                options.value?.setErrors(errorsUnder(failed, 'options'));
            },
            onSuccess: () => {
                answered = true;
                open.value = false;
            },
            onFinish: () => {
                processing.value = false;
                // A streamed file leaves the page for its download link, which answers neither.
                if (answered) return;
                open.value = false;
                void toast({ status: 'info', title: t('exports.dialog.downloading') });
            },
        },
    );
}
</script>

<template>
    <ResponsiveDialog :open="open" @update:open="change">
        <ResponsiveDialogContent class="sm:max-w-lg!">
            <DialogHeader>
                <DialogTitle>{{ recordHeading(action, t) ?? t('exports.dialog.heading', { label }) }}</DialogTitle>
                <DialogDescription v-if="description">{{ description }}</DialogDescription>
            </DialogHeader>
            <FieldGroup :class="DIALOG_BODY">
                <FieldSet :data-invalid="!!errors.columns || undefined">
                    <FieldLegend variant="label">{{ t('exports.dialog.columns') }}</FieldLegend>
                    <div class="grid gap-3 sm:grid-cols-2">
                        <Field
                            v-for="(column, index) in exporter.columns"
                            :key="column.name"
                            orientation="horizontal"
                            class="choice-row"
                        >
                            <Checkbox
                                :id="`${id}-column-${index}`"
                                :checked="columns.includes(column.name)"
                                :aria-invalid="!!errors.columns || undefined"
                                @checked-change="(on) => check(column.name, on === true)"
                            />
                            <FieldContent>
                                <FieldLabel :for="`${id}-column-${index}`" class="font-normal">
                                    {{ column.label }}
                                </FieldLabel>
                            </FieldContent>
                        </Field>
                    </div>
                    <FieldError>{{ errors.columns }}</FieldError>
                </FieldSet>
                <FieldSet v-if="exporter.formats.length > 1" :data-invalid="!!errors.format || undefined">
                    <FieldLegend :id="`${id}-format`" variant="label">{{ t('exports.dialog.format') }}</FieldLegend>
                    <RadioGroup
                        :value="format"
                        :aria-labelledby="`${id}-format`"
                        class="flex flex-wrap gap-x-6 gap-y-3"
                        @value-change="(next) => (format = next as ExportFormat)"
                    >
                        <Field
                            v-for="option in exporter.formats"
                            :key="option"
                            orientation="horizontal"
                            class="choice-row w-auto"
                        >
                            <RadioGroupItem :id="`${id}-format-${option}`" :value="option" />
                            <FieldLabel :for="`${id}-format-${option}`" class="font-normal">
                                {{ exporter.formatLabels?.[option] ?? FORMATS[option] ?? option }}
                            </FieldLabel>
                        </Field>
                    </RadioGroup>
                    <FieldError>{{ errors.format }}</FieldError>
                </FieldSet>
                <PartSuspense v-if="exporter.options">
                    <TransferOptions
                        :components="exporter.options"
                        :option-labels="exporter.optionLabels"
                        :url="url"
                        :resource-url="resourceUrl"
                        @store="(store) => (options = store)"
                    />
                </PartSuspense>
            </FieldGroup>
            <DialogFooter>
                <Button variant="outline" :disabled="processing" @click="open = false">{{
                    t('actions.cancel')
                }}</Button>
                <Button
                    :pending="processing"
                    :disabled="columns.length === 0 || (!!exporter.options && !options)"
                    @click="submit"
                >
                    {{ action.modalSubmitActionLabel ?? t('exports.dialog.submit') }}
                </Button>
            </DialogFooter>
        </ResponsiveDialogContent>
    </ResponsiveDialog>
</template>
