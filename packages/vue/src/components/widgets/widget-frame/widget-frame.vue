<script setup lang="ts">
import { SectionBody } from '@/components/patterns/section';
import { Card, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { cn } from '@/lib/cn';

// A widget's card. A header is as high as one with a chart's controls at its end, so that the charts of a row start level.
const { headingAs = 'h2' } = defineProps<{
    heading?: string | null;
    headingAs?: 'h2' | 'h5';
    description?: string | null;
}>();
defineSlots<{
    default?: () => unknown;
    // On a chart's title's line, which is one step smaller, as the chart's card is a part of a row.
    tools?: () => unknown;
}>();
</script>

<template>
    <Card data-halogen-card="" :class="cn('h-full', $slots.tools && '@container gap-3 py-3')">
        <div v-if="$slots.tools" class="flex min-h-7 flex-wrap items-center gap-x-4 gap-y-1 px-(--card-spacing)">
            <component :is="headingAs" v-if="heading" class="min-w-0 truncate text-sm font-medium">
                {{ heading }}
            </component>
            <slot name="tools" />
            <p v-if="description" class="basis-full text-sm text-muted-foreground">{{ description }}</p>
        </div>
        <CardHeader v-else-if="heading">
            <CardTitle>
                <component :is="headingAs">{{ heading }}</component>
            </CardTitle>
            <CardDescription v-if="description">{{ description }}</CardDescription>
        </CardHeader>
        <SectionBody><slot /></SectionBody>
    </Card>
</template>
