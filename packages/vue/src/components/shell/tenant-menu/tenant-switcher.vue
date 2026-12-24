<script setup lang="ts">
import type { PanelTenant } from '@halogenhq/core';
import { filterTenants, isTenantSearchable } from '@halogenhq/core/tenant-menu';
import { CheckIcon } from '@lucide/vue';
import { computed, ref, useId } from 'vue';
import { Input } from '@/components/ui/input';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useTenants } from '@/lib/use-tenant-menu';
import { ENTRY } from './entry';
import TenantAvatar from './tenant-avatar.vue';
import TenantLink from './tenant-link.vue';

// The current tenant leads, checked, and the others follow under "Switch to".
const { current, open } = defineProps<{ current: PanelTenant; open: boolean }>();
const emit = defineEmits<{ visit: [] }>();
const t = useTranslator();
const all = useTenants(() => open);
const search = ref('');
const heading = useId();
const isSearchable = computed(() => !!all.value && isTenantSearchable(all.value));
const shown = computed(() => (isSearchable.value ? filterTenants(all.value ?? [], search.value) : (all.value ?? [])));
</script>

<template>
    <div v-if="!all" class="flex flex-col gap-1 p-1" aria-busy="true" :aria-label="t('controls.pending')">
        <Skeleton class="h-6 w-full" />
        <Skeleton class="h-6 w-3/4" />
    </div>
    <div v-else-if="all.length > 0" class="flex flex-col gap-1">
        <p aria-current="true" :class="cn(ENTRY, 'pointer-events-none')">
            <TenantAvatar :name="current.name" :avatar-url="current.avatarUrl" class="size-6" />
            <span class="truncate">{{ current.name }}</span>
            <CheckIcon aria-hidden="true" class="ms-auto size-4" />
        </p>
        <Input
            v-if="isSearchable"
            v-model="search"
            type="search"
            :aria-label="t('tenancy.menu.search.label')"
            :placeholder="t('tenancy.menu.search.placeholder')"
        />
        <p :id="heading" class="px-1.5 py-1 text-xs text-muted-foreground">{{ t('tenancy.menu.switch') }}</p>
        <p v-if="shown.length === 0" class="px-1.5 py-1 text-sm text-muted-foreground" role="status">
            {{ t('tenancy.menu.search.empty') }}
        </p>
        <ul v-else :aria-labelledby="heading">
            <li v-for="tenant in shown" :key="tenant.url">
                <TenantLink :href="tenant.url" :class="ENTRY" @click="emit('visit')">
                    <TenantAvatar :name="tenant.name" :avatar-url="tenant.avatarUrl" class="size-6" />
                    <span class="truncate">{{ tenant.name }}</span>
                </TenantLink>
            </li>
        </ul>
    </div>
</template>
