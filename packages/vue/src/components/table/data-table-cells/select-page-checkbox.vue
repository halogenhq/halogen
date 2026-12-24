<script setup lang="ts">
import { CheckIcon, MinusIcon } from '@lucide/vue';
import { Checkbox, CheckboxIndicator } from '@ui-sdk/vue/checkbox';
import { useTranslator } from '@/lib/i18n';
import { useRows } from './context';

// The registry's checkbox draws a partial selection as its check on no fill, which reads as a disabled checked box, so
// the page's checkbox takes UI SDK's parts in the registry's look, filled with a dash while some rows are selected.
const rows = useRows();
const t = useTranslator();

const classes = [
    'relative flex size-4 shrink-0 items-center justify-center rounded-[4px] border border-input transition-colors outline-none after:absolute after:-inset-x-3 after:-inset-y-2 focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50',
    'data-checked:border-primary data-checked:bg-primary data-checked:text-primary-foreground data-indeterminate:border-primary data-indeterminate:bg-primary data-indeterminate:text-primary-foreground dark:data-checked:bg-primary dark:data-indeterminate:bg-primary',
];
</script>

<template>
    <span v-if="rows.choosesOne" class="sr-only">{{ t('table.selection.select_row') }}</span>
    <Checkbox
        v-else
        data-select-page=""
        :aria-label="t('table.selection.select_page')"
        :checked="rows.selected.page === 'some' ? 'indeterminate' : rows.selected.page === 'all'"
        :class="classes"
        @checked-change="(next) => rows.selection.togglePage(next === true)"
    >
        <CheckboxIndicator class="grid place-content-center text-current">
            <MinusIcon v-if="rows.selected.page === 'some'" aria-hidden="true" class="size-3.5" />
            <CheckIcon v-else aria-hidden="true" class="size-3.5" />
        </CheckboxIndicator>
    </Checkbox>
</template>
