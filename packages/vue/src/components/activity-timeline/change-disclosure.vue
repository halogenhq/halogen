<script setup lang="ts">
import { Button } from '@/components/patterns/button';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';

defineProps<{ label: string }>();
</script>

<template>
    <Collapsible>
        <CollapsibleTrigger>
            <template #render="{ props, children }">
                <Button variant="link" size="sm" class="h-auto p-0" v-bind="props">
                    <component :is="children" />
                </Button>
            </template>
            {{ label }}
        </CollapsibleTrigger>
        <CollapsibleContent class="mt-1 grid gap-1"><slot /></CollapsibleContent>
    </Collapsible>
</template>
