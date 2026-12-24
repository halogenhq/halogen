<script setup lang="ts">
import { TraceCollapsibleTrigger } from '@/components/ui/trace';
</script>

<!-- The trigger of a line that opens. The registry's chevron points right in either direction of reading. -->
<template>
    <TraceCollapsibleTrigger class="min-h-6 rtl:not-aria-expanded:*:data-[slot=trace-icon]:-scale-x-100">
        <slot />
    </TraceCollapsibleTrigger>
</template>
