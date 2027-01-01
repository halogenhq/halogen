<script lang="ts">
import { chunks } from '@/components/form/form-chunks';
import { lazyPart } from '@/lib/lazy';

const EntryView = lazyPart(chunks.entry);
</script>

<script setup lang="ts">
import { entryValue, type CustomEntry, type EntryComponent } from '@halogenhq/core';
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
                :value="entryValue(record, component)"
                :values="record"
                :url="context.entryUrls[component.name]"
                :id-prefix="context.idPrefix"
            />
            <template #fallback><Skeleton class="h-8" /></template>
        </PartSuspense>
    </div>
</template>
