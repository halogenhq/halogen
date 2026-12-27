<script setup lang="ts">
import type { DevicesState } from '@halogenhq/core';
import { computed } from 'vue';
import DeviceRow from '@/components/devices/device-row.vue';
import LogOutOthers from '@/components/devices/log-out-others.vue';
import { sectionId } from '@/components/fields/section.vue';
import { Section } from '@/components/patterns/section';
import { ItemGroup } from '@/components/ui/item';
import { useTranslator } from '@/lib/i18n';

// Where the user is logged in. A server that can't list the devices still logs the others out.
const { state } = defineProps<{ state: DevicesState }>();
const t = useTranslator();
const title = computed(() => t('auth.devices.title'));
</script>

<template>
    <Section :id="sectionId(title)" aside :title="title">
        <ItemGroup v-if="state.items" class="gap-4">
            <DeviceRow v-for="(device, index) in state.items" :key="index" :device="device" />
            <p v-if="state.more" class="text-sm text-muted-foreground">
                {{ t('auth.devices.more', { count: state.more }) }}
            </p>
        </ItemGroup>
        <p v-else class="text-sm text-muted-foreground">{{ t('auth.devices.others') }}</p>
        <template v-if="state.logoutUrl" #footer><LogOutOthers :url="state.logoutUrl" /></template>
    </Section>
</template>
