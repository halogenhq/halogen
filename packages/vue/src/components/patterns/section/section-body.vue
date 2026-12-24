<script setup lang="ts">
import { CardContent } from '@/components/ui/card';
import InCard from './in-card.vue';
</script>

<template>
    <!-- A card's body, which lays out what it holds by the card's own width. The cards inside it draw themselves. -->
    <CardContent class="min-w-0">
        <InCard :value="false">
            <div class="@container min-w-0"><slot /></div>
        </InCard>
    </CardContent>
</template>
