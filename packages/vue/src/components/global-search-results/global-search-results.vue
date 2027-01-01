<script setup lang="ts">
import type { GlobalSearchResultGroup } from '@halogenhq/core';
import { CornerDownRightIcon, ExternalLinkIcon, FileSearchIcon, ListIcon } from '@lucide/vue';
import CommandRow from '@/components/shell/command-row.vue';
import { CommandGroup } from '@/components/ui/command';
import { useTranslator } from '@/lib/i18n';
import { RECORD_VALUE } from './record-value';

// A group per resource, in the server's order. A screen reader names an action with the record's title.
const { groups } = defineProps<{ groups: GlobalSearchResultGroup[] }>();
const emit = defineEmits<{ visit: [url: string, newTab?: boolean] }>();
const t = useTranslator();

// A resource's group, or a global search provider's, which a resource's slug never matches.
const sourceOf = (group: GlobalSearchResultGroup) => group.resource ?? `provider:${group.provider}`;
const detailsOf = (result: GlobalSearchResultGroup['results'][number]) =>
    (result.details ?? []).map((detail) => `${detail.label}: ${detail.value}`).join(' · ');
</script>

<template>
    <CommandGroup v-for="group in groups" :key="sourceOf(group)" :heading="group.label">
        <template v-for="result in group.results" :key="result.url">
            <CommandRow
                :value="`${RECORD_VALUE}${sourceOf(group)}:${result.url}`"
                :label="result.title"
                :href="result.url"
                @select="() => emit('visit', result.url)"
            >
                <FileSearchIcon />
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="truncate">{{ result.title }}</span>
                    <span v-if="detailsOf(result)" class="truncate text-xs text-muted-foreground">{{
                        detailsOf(result)
                    }}</span>
                </span>
            </CommandRow>
            <CommandRow
                v-for="action in result.actions ?? []"
                :key="action.name"
                :value="`${RECORD_VALUE}${sourceOf(group)}:${result.url}:${action.name}`"
                :label="`${action.label}: ${result.title}`"
                :aria-label="`${action.label}: ${result.title}`"
                :href="action.url"
                class="ps-10"
                @select="() => emit('visit', action.url, action.openUrlInNewTab)"
            >
                <ExternalLinkIcon v-if="action.openUrlInNewTab" />
                <CornerDownRightIcon v-else class="rtl:rotate-180" />
                <span class="min-w-0 flex-1 truncate">{{ action.label }}</span>
            </CommandRow>
        </template>
        <CommandRow
            v-if="group.allResultsUrl"
            :value="`${RECORD_VALUE}${sourceOf(group)}:all`"
            :label="t('global_search.all_results', { label: group.label })"
            :href="group.allResultsUrl"
            @select="() => emit('visit', group.allResultsUrl!)"
        >
            <ListIcon />
            <span class="min-w-0 flex-1 truncate">{{ t('global_search.all_results', { label: group.label }) }}</span>
        </CommandRow>
    </CommandGroup>
</template>
