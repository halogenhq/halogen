<script setup lang="ts">
import { AvatarImage as AvatarImagePrimitive } from '@ui-sdk/vue/avatar';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'aspect-square size-full rounded-full object-cover';
</script>

<template>
    <AvatarImagePrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </AvatarImagePrimitive>
</template>
