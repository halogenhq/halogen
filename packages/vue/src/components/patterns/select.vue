<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { Button } from '@/components/patterns/button';
import { cn } from '@/lib/cn';

// A button that opens a list, a tree or a grid of its own and shows what it holds, drawn as a select is.
const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();
</script>

<template>
    <Button variant="outline" :class="cn('w-full justify-between border-input bg-transparent font-normal', className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </Button>
</template>
