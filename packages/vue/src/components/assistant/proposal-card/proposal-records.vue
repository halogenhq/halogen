<script setup lang="ts">
import type { Proposal } from '@halogenhq/core';
import { namesItsRecord } from '@halogenhq/core/assistant';
import { Link } from '@inertiajs/vue3';
import { computed } from 'vue';
import { useTranslator } from '@/lib/i18n';

// A proposal's records, each with the first line that tells it apart, and how many more the approval writes. The one
// record that the summary names keeps its line alone.
const { proposal } = defineProps<{ proposal: Proposal }>();

// The records that a card names before it counts the rest.
const NAMED_RECORDS = 5;

const t = useTranslator();
const named = computed(() => proposal.records.slice(0, NAMED_RECORDS));
// The approval runs on every record that the proposal froze, so the card counts those it doesn't name.
const unnamed = computed(() => (proposal.count ?? proposal.records.length) - named.value.length);
</script>

<template>
    <template v-if="named.length > 0">
        <template v-if="namesItsRecord(proposal)">
            <p v-if="named[0].description" class="text-muted-foreground">{{ named[0].description }}</p>
        </template>
        <!-- A gap between the links keeps each a 24 px target, which stacked lines of text aren't. -->
        <ul v-else class="flex list-disc flex-col gap-2 ps-5">
            <li v-for="(record, index) in named" :key="index">
                <Link v-if="record.url" class="underline underline-offset-4" :href="record.url">{{ record.title }}</Link
                ><template v-else>{{ record.title }}</template>
                <p v-if="record.description" class="truncate text-muted-foreground">{{ record.description }}</p>
            </li>
            <li v-if="unnamed > 0" class="text-muted-foreground">
                {{ t('assistant.proposal.more', { count: unnamed }) }}
            </li>
        </ul>
    </template>
</template>
