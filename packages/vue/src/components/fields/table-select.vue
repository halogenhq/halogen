<script setup lang="ts">
import { modalWidth, type SelectOption, type SelectTable } from '@halogenhq/core';
import type { ListParams } from '@halogenhq/core/table';
import { computed, ref, shallowRef, useTemplateRef, watch, type ComponentPublicInstance } from 'vue';
import type { Related } from '@/components/fields/select-relationship';
import TableSelectChoices from '@/components/fields/table-select-choices.vue';
import { Button } from '@/components/patterns/button';
import { DIALOG_BODY, ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Skeleton } from '@/components/ui/skeleton';
import { getJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';

// The table of the related resource over the records that the select offers, whose search, sort, filters, tab and page
// stay in the modal, so the page and its form keep theirs. The choices stay too as the table moves on.
const { url, params, chosen, multiple, maxItems } = defineProps<{
    // The select's endpoint, whose query string takes the table's state, as a list's does.
    url: string;
    params: Related['params'];
    title: string;
    chosen: SelectOption[];
    multiple: boolean;
    // What a multiple select holds at most.
    maxItems: number | null;
    // They show but can't be chosen.
    disabledOptions: string[];
}>();
const emit = defineEmits<{
    choose: [options: SelectOption[]];
    // Once the modal's closing animation has ended.
    closed: [];
}>();
const t = useTranslator();
const heading = useTemplateRef<ComponentPublicInstance>('heading');
const open = ref(true);
const choices = shallowRef(chosen);

// A dialog renders in place, so the page's form would hold the table's inputs: the body holds it instead.
const body = document.body;

// The table stays as it is while the next page of it loads, and after one that failed to.
const query = shallowRef<ListParams>({});
const table = shallowRef<SelectTable>();
const state = ref<'loading' | 'loaded' | 'failed'>('loading');
const sent = computed(() => JSON.stringify({ ...query.value, ...params }));
watch(
    [() => url, sent],
    async ([address, asked], _, onCleanup) => {
        state.value = 'loading';
        const controller = new AbortController();
        onCleanup(() => controller.abort());
        try {
            table.value = await getJson<SelectTable>(address, {
                params: JSON.parse(asked) as Record<string, unknown>,
                signal: controller.signal,
            });
            state.value = 'loaded';
        } catch {
            if (!controller.signal.aborted) state.value = 'failed';
        }
    },
    { immediate: true },
);

function select(options: SelectOption[], selected: boolean) {
    const keys = options.map((option) => option.value);
    const held = choices.value;
    if (!selected) choices.value = held.filter((choice) => !keys.includes(choice.value));
    else if (!multiple) choices.value = options.slice(-1);
    else {
        const added = options.filter((option) => !held.some(({ value }) => value === option.value));
        choices.value = [...held, ...added].slice(0, maxItems ?? undefined);
    }
}

const summary = computed(() => {
    if (!multiple) return choices.value[0]?.label;
    const count = choices.value.length;
    return maxItems === null
        ? t('table.selection.count', { count })
        : t('forms.fields.select.table_count', { count, max: maxItems });
});

function choose() {
    emit('choose', choices.value);
    open.value = false;
}
</script>

<template>
    <ResponsiveDialog
        v-model:open="open"
        :container="body"
        @open-change-complete="(next: boolean) => next || emit('closed')"
    >
        <ResponsiveDialogContent
            :class="modalWidth(null, '5xl')"
            :initial-focus="() => (heading?.$el as HTMLElement | undefined) ?? null"
        >
            <DialogHeader class="pe-8">
                <DialogTitle ref="heading" :tabindex="-1" class="outline-none">{{ title }}</DialogTitle>
            </DialogHeader>
            <div :class="DIALOG_BODY">
                <TableSelectChoices
                    v-if="table"
                    :table="table"
                    :loading="state === 'loading'"
                    :choices="choices"
                    :multiple="multiple"
                    :disabled-options="disabledOptions"
                    @visit="(next) => (query = next)"
                    @choose="select"
                />
                <p v-if="state === 'failed'" role="alert" class="text-sm text-destructive">
                    {{ t('forms.fields.select.table_failed') }}
                </p>
                <Skeleton v-else-if="!table" class="h-96 w-full" />
            </div>
            <DialogFooter class="sm:items-center">
                <p role="status" class="min-w-0 truncate text-sm text-muted-foreground sm:me-auto">{{ summary }}</p>
                <Button type="button" variant="outline" @click="open = false">{{ t('actions.cancel') }}</Button>
                <Button type="button" @click="choose">{{ t('forms.fields.select.table_choose') }}</Button>
            </DialogFooter>
        </ResponsiveDialogContent>
    </ResponsiveDialog>
</template>
