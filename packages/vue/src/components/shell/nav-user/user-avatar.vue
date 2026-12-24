<script setup lang="ts">
import { avatarClass, initials, type PanelUser } from '@halogenhq/core';
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';

// Decorative, the image and the initials alike: the user's name follows it.
const { user } = defineProps<{ user: PanelUser }>();
</script>

<template>
    <Avatar aria-hidden="true">
        <AvatarImage v-if="user.avatarUrl" :src="user.avatarUrl" alt="" />
        <AvatarFallback aria-hidden="true" :class="avatarClass(user.name)">{{ initials(user.name) }}</AvatarFallback>
    </Avatar>
</template>
