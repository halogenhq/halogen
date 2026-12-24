<script setup lang="ts">
import type { PanelTenant } from '@halogenhq/core';
import { ChevronsUpDownIcon } from '@lucide/vue';
import { cn } from '@/lib/cn';

// The brand row above already shows the logo, which a tenant's avatar often repeats, so the trigger names the tenant
// alone. The rail has no room for the name, and shows its initials there instead. The label is muted in the tone of
// the surface under the trigger, which the sidebar's accent replaces as it opens.
const { tenant, muted } = defineProps<{ tenant: PanelTenant; muted: string }>();
</script>

<template>
    <span class="grid flex-1 text-start text-sm leading-tight">
        <span v-if="tenant.label" :class="cn('truncate text-xs', muted)">{{ tenant.label }}</span>
        <span class="truncate font-medium">{{ tenant.name }}</span>
    </span>
    <ChevronsUpDownIcon aria-hidden="true" class="ms-auto size-4" />
</template>
