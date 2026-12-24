<script setup lang="ts">
import { inject } from 'vue';
import { useIsBelow } from '@/lib/use-breakpoint';
import { PAGE_DOCK } from './context';

// On a phone, the end of a form's bar takes the page's actions, folded into their menu.
const dock = inject(PAGE_DOCK, null);
const isPhone = useIsBelow('sm');
const setSlot = (element: unknown) => void (dock!.slot.value = element as HTMLElement | null);
</script>

<template>
    <div v-if="isPhone && dock" :ref="setSlot" class="flex empty:hidden" />
</template>
