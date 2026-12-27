<script setup lang="ts">
import type { FiltersFormSection } from '@halogenhq/core';
import { ChevronDownIcon } from '@lucide/vue';
import { useId } from 'vue';
import { Button } from '@/components/patterns/button';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';

// The filters alone without a section, and under its heading otherwise.
const { section } = defineProps<{ section: FiltersFormSection | undefined }>();

const heading = useId();
</script>

<template>
    <div v-if="!section"><slot /></div>
    <section v-else-if="!section.collapsible" :aria-labelledby="heading" class="flex flex-col gap-2">
        <span :id="heading" class="text-sm font-medium">{{ section.heading }}</span>
        <p v-if="section.description" class="text-sm text-muted-foreground">{{ section.description }}</p>
        <slot />
    </section>
    <section v-else :aria-labelledby="heading">
        <Collapsible default-open class="flex flex-col gap-2">
            <CollapsibleTrigger>
                <template #render="{ props, children }">
                    <Button type="button" variant="ghost" size="sm" class="group -ms-2.75 self-start" v-bind="props">
                        <component :is="children" />
                    </Button>
                </template>
                <span :id="heading" class="text-sm font-medium">{{ section.heading }}</span>
                <ChevronDownIcon class="transition-transform group-data-closed:-rotate-90" />
            </CollapsibleTrigger>
            <CollapsibleContent keep-mounted class="flex flex-col gap-2">
                <p v-if="section.description" class="text-sm text-muted-foreground">{{ section.description }}</p>
                <slot />
            </CollapsibleContent>
        </Collapsible>
    </section>
</template>
