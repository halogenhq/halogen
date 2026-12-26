<script setup lang="ts">
import { CardContent } from '@/components/ui/card';
import InCard from './in-card.vue';
import { cn } from '@/lib/cn';

const { fills = false } = defineProps<{ fills?: boolean }>();
// As high as a card that its row stretches, which centres an empty state.
const filling = () => fills && 'flex flex-1 flex-col';
</script>

<template>
    <!-- A card's body, which lays out what it holds by the card's own width. The cards inside it draw themselves. -->
    <CardContent :class="cn('min-w-0', filling())">
        <InCard :value="false">
            <div :class="cn('@container min-w-0', filling())"><slot /></div>
        </InCard>
    </CardContent>
</template>
