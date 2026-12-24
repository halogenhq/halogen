<script lang="ts">
import { entryChunk } from '@/components/form/form-chunks';
import { lazyPart } from '@/lib/lazy';

const EntryView = lazyPart(entryChunk);
</script>

<script setup lang="ts">
import type { CustomEntry, EntryComponent } from '@halogenhq/core';
import type { FormContext } from '@/components/form/form-field';
import PartSuspense from '@/components/suspense.vue';
import { Skeleton } from '@/components/ui/skeleton';
import { useFormSelector } from '@/lib/use-form-store';

const { context } = defineProps<{ component: EntryComponent | CustomEntry; context: FormContext }>();
const record = useFormSelector(context.store, (form) => form.record);
</script>

<template>
    <div class="min-w-0">
        <PartSuspense>
            <EntryView
                :component="component"
                :value="record?.[component.name]"
                :values="record"
                :url="context.entryUrls[component.name]"
            />
            <template #fallback><Skeleton class="h-8" /></template>
        </PartSuspense>
    </div>
</template>
