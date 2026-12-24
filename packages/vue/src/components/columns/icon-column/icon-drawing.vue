<script setup lang="ts">
import type { Icon as IconName } from '@halogenhq/core';
import { CircleCheckIcon, CircleXIcon } from '@lucide/vue';
import { Placeholder } from '@/components/columns/placeholder';
import Icon from '@/components/icon.vue';

// The named icon, or the check or the cross of a `boolean` without one.
const { name, boolean, placeholder } = defineProps<{
    name: IconName | undefined;
    // `null` for any other value, whose place says that no icon has its name.
    boolean: true | false | null;
    placeholder?: string | null;
}>();
</script>

<template>
    <Icon v-if="name" :name="name">
        <template v-if="boolean === null" #missing><Placeholder :text="placeholder" /></template>
    </Icon>
    <CircleCheckIcon v-else-if="boolean" />
    <CircleXIcon v-else />
</template>
