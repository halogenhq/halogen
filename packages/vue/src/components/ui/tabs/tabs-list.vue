<script lang="ts">
import { cva, type VariantProps } from 'class-variance-authority';

export const tabsListVariants = cva(
    'group/tabs-list inline-flex w-fit items-center justify-center rounded-lg p-[3px] text-muted-foreground group-data-horizontal/tabs:h-8 group-data-vertical/tabs:h-fit group-data-vertical/tabs:flex-col data-[variant=line]:rounded-none',
    {
        variants: {
            variant: {
                default: 'bg-muted',
                line: 'gap-1 bg-transparent',
            },
        },
        defaultVariants: {
            variant: 'default',
        },
    },
);

type TabsListVariants = VariantProps<typeof tabsListVariants>;
</script>

<script setup lang="ts">
import { TabsList as TabsListPrimitive } from '@ui-sdk/vue/tabs';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { variant = 'default', class: className } = defineProps<{
    variant?: TabsListVariants['variant'];
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <TabsListPrimitive :data-variant="variant" :class="cn(tabsListVariants({ variant }), className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </TabsListPrimitive>
</template>
