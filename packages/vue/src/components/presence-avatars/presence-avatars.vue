<script setup lang="ts">
import { avatarClass, initials, type PresenceMember } from '@halogenhq/core';
import { Avatar, AvatarFallback, AvatarGroup, AvatarGroupCount, AvatarImage } from '@/components/ui/avatar';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { cn } from '@/lib/cn';

// A group counts the members past it.
const SHOWN = 3;

// `label` names the group, and each member's tooltip their avatar.
const {
    members,
    size = 'default',
    label,
} = defineProps<{ members: PresenceMember[]; size?: 'default' | 'sm'; label: string }>();
</script>

<template>
    <AvatarGroup v-if="members.length > 0" role="group" :aria-label="label">
        <Tooltip v-for="member in members.slice(0, SHOWN)" :key="String(member.id)" type="label">
            <TooltipTrigger>
                <!-- An image, which the tooltip may name: a plain element may not take a name. -->
                <template #render="{ props, children }">
                    <Avatar :size="size" v-bind="props" role="img"><component :is="children" /></Avatar>
                </template>
                <AvatarImage v-if="member.avatarUrl" :src="member.avatarUrl" alt="" />
                <AvatarFallback aria-hidden="true" :class="avatarClass(member.name)">{{
                    initials(member.name)
                }}</AvatarFallback>
            </TooltipTrigger>
            <TooltipContent>{{ member.name }}</TooltipContent>
        </Tooltip>
        <AvatarGroupCount v-if="members.length > SHOWN" :class="cn(size === 'sm' && 'size-6 text-xs')"
            >+{{ members.length - SHOWN }}</AvatarGroupCount
        >
    </AvatarGroup>
</template>
