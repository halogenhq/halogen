<script setup lang="ts">
import { Card, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';

// The card of an overview's figures, which fill it to its edges under its heading.
const { headingAs = 'h2' } = defineProps<{
    heading?: string | null;
    headingAs?: 'h2' | 'h5';
    description?: string | null;
}>();
</script>

<template>
    <Card data-halogen-card="" class="gap-0 overflow-clip py-0">
        <CardHeader v-if="heading" class="py-4">
            <CardTitle class="text-sm">
                <component :is="headingAs">{{ heading }}</component>
            </CardTitle>
            <CardDescription v-if="description">{{ description }}</CardDescription>
        </CardHeader>
        <slot />
    </Card>
</template>
