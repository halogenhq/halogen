<script setup lang="ts">
import { avatarClass, initials, type DiscussionUser } from '@halogenhq/core';
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';

const { author } = defineProps<{ author?: DiscussionUser | null }>();
</script>

<template>
    <Avatar class="size-8 shrink-0">
        <AvatarImage v-if="author?.avatarUrl" :src="author.avatarUrl" alt="" />
        <AvatarFallback :class="author ? avatarClass(author.name) : undefined">{{
            author ? initials(author.name) : ''
        }}</AvatarFallback>
    </Avatar>
</template>
