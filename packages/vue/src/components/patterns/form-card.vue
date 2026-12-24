<script setup lang="ts">
import { InCard } from '@/components/patterns/section';
import { Card, CardContent, CardFooter } from '@/components/ui/card';

// The card of a form that shares its page with others, with the form's own buttons in its footer. Its sections draw no
// card of their own.
defineSlots<{ default?: () => unknown; footer?: () => unknown }>();
</script>

<template>
    <Card data-halogen-card="" class="overflow-visible">
        <CardContent class="min-w-0">
            <InCard :value="true"><slot /></InCard>
        </CardContent>
        <CardFooter class="flex-wrap gap-2"><slot name="footer" /></CardFooter>
    </Card>
</template>
