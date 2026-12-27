<script setup lang="ts">
import { ArrowDownIcon, ArrowLeftIcon, ArrowRightIcon, ArrowUpIcon } from '@lucide/vue';
import { useTranslator } from '@/lib/i18n';
import MoveButton from './move-button.vue';

// They move an item one place each, for who can't drag it. `inline` ones fit in a chip, whose list runs along a line.
defineProps<{ value: string; label: string; inline?: boolean }>();
const t = useTranslator();
</script>

<template>
    <template v-if="inline">
        <MoveButton :value="value" :by="-1" size="icon-xs" :name="t('forms.fields.chips.move_back', { label })">
            <ArrowLeftIcon aria-hidden="true" class="rtl:rotate-180" />
        </MoveButton>
        <MoveButton :value="value" :by="1" size="icon-xs" :name="t('forms.fields.chips.move_forward', { label })">
            <ArrowRightIcon aria-hidden="true" class="rtl:rotate-180" />
        </MoveButton>
    </template>
    <template v-else>
        <MoveButton :value="value" :by="-1" :name="t('forms.fields.sortable.move_up', { label })">
            <ArrowUpIcon aria-hidden="true" />
        </MoveButton>
        <MoveButton :value="value" :by="1" :name="t('forms.fields.sortable.move_down', { label })">
            <ArrowDownIcon aria-hidden="true" />
        </MoveButton>
    </template>
</template>
