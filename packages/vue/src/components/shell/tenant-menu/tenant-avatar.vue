<script setup lang="ts">
import { initials } from '@halogenhq/core';
import type { HTMLAttributes } from 'vue';
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
import { cn } from '@/lib/cn';

// Decorative, the image and the initials alike: the tenant's name follows it.
const {
    name,
    avatarUrl,
    class: className,
} = defineProps<{ name: string; avatarUrl?: string; class?: HTMLAttributes['class'] }>();
</script>

<template>
    <Avatar aria-hidden="true" :class="cn('rounded-lg after:rounded-lg', className)">
        <AvatarImage v-if="avatarUrl" :src="avatarUrl" alt="" class="rounded-lg" />
        <AvatarFallback aria-hidden="true" class="rounded-lg">{{ initials(name) }}</AvatarFallback>
    </Avatar>
</template>
