<script setup lang="ts">
import type { ActivityChange } from '@halogenhq/core';
import { changeParts, isLongChange } from '@halogenhq/core/activity';
import { ArrowRightIcon } from '@lucide/vue';
import { computed } from 'vue';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import ChangeDisclosure from './change-disclosure.vue';
import ChangedValue from './changed-value.vue';
import PartsOfChange from './parts-of-change.vue';

// What a change says under its field's label. `only` is the one side that an added or a removed item has.
const { change, only } = defineProps<{ change: ActivityChange; only?: 'old' | 'new' }>();
const t = useTranslator();
const locale = useFormattingLocale();
const parts = computed(() => (change.masked ? undefined : changeParts(change, t, locale.value)));
</script>

<template>
    <span v-if="change.masked" class="text-muted-foreground italic">{{ t('activity.changed') }}</span>
    <PartsOfChange v-else-if="parts" :parts="parts" />
    <ChangeDisclosure v-else-if="isLongChange(change)" :label="t('activity.show_change')">
        <ChangedValue v-if="only !== 'new'" :change="change" is-old :struck="!only" />
        <ChangedValue v-if="only !== 'old'" :change="change" />
    </ChangeDisclosure>
    <span v-else class="flex flex-wrap items-center gap-x-2 gap-y-1">
        <ChangedValue v-if="only !== 'new'" :change="change" is-old :struck="!only" />
        <ArrowRightIcon v-if="!only" aria-hidden="true" class="size-3.5 text-muted-foreground rtl:rotate-180" />
        <ChangedValue v-if="only !== 'old'" :change="change" />
    </span>
</template>
