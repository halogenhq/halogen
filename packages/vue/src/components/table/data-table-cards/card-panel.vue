<script setup lang="ts">
import { ChevronDownIcon } from '@lucide/vue';
import { ref } from 'vue';
import { Button } from '@/components/patterns/button';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

const { collapsed } = defineProps<{ collapsible: boolean; collapsed: boolean }>();
const t = useTranslator();
const open = ref(!collapsed);

const SURFACE = 'flex flex-col gap-2 rounded-md bg-muted p-3';
</script>

<template>
    <div v-if="!collapsible" :class="SURFACE"><slot /></div>
    <Collapsible v-else v-model:open="open" class="flex flex-col items-start gap-2">
        <CollapsibleTrigger>
            <template #render="{ props, children }">
                <Button type="button" variant="ghost" size="sm" v-bind="props" class="-ms-2.75">
                    <component :is="children" />
                </Button>
            </template>
            {{ t(open ? 'table.panel.hide' : 'table.panel.show') }}
            <ChevronDownIcon aria-hidden="true" data-icon="inline-end" :class="open ? 'rotate-180' : undefined" />
        </CollapsibleTrigger>
        <CollapsibleContent :class="cn(SURFACE, 'w-full')"><slot /></CollapsibleContent>
    </Collapsible>
</template>
