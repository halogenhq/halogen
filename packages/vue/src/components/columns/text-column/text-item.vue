<script setup lang="ts">
import { avatarClass, initials } from '@halogenhq/core';
import { forValue, valueText } from '@halogenhq/core/table';
import type { TextFormat } from '@halogenhq/core/value-look';
import { computed } from 'vue';
import TextValue from './text-value.vue';
import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { cn } from '@/lib/cn';

const { format, item, last } = defineProps<{ format: TextFormat; item: unknown; last?: boolean }>();

const name = computed(() => forValue(format.labels, item)?.label ?? valueText(item));
</script>

<template>
    <TextValue v-if="!format.avatar" :format="format" :item="item" :last="last" />
    <span v-else class="inline-flex max-w-full items-center gap-2 align-middle">
        <!-- Decorative: the name follows it. -->
        <Avatar size="sm" aria-hidden="true">
            <AvatarFallback :class="cn('font-semibold group-data-[size=sm]/avatar:text-[0.625rem]', avatarClass(name))">
                {{ initials(name) }}
            </AvatarFallback>
        </Avatar>
        <span class="min-w-0 truncate"><TextValue :format="format" :item="item" :last="last" /></span>
    </span>
</template>
