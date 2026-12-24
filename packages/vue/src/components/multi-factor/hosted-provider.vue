<script setup lang="ts">
import type { Action, MultiFactorAuthenticationProviderState } from '@halogenhq/core';
import { ShieldCheckIcon } from '@lucide/vue';
import { computed } from 'vue';
import { useActionRunner } from '@/components/actions/action-runner';
import Icon from '@/components/icon.vue';
import Factor from '@/components/multi-factor/factor.vue';
import { Button } from '@/components/patterns/button';

// Of the host's or a plugin's own, such as codes by text message. The server offers the user its actions, such as
// setting it up.
const { base, provider } = defineProps<{ base: string; provider: MultiFactorAuthenticationProviderState }>();
const url = computed(() => `${base}/${encodeURIComponent(provider.id)}`);
const runner = useActionRunner(() => ({ slug: provider.id, resourceUrl: url.value }));
const endpoint = (action: Action) => `${url.value}/actions/${encodeURIComponent(action.name)}`;
const run = (action: Action, event: MouseEvent) =>
    runner.run(action, endpoint(action), event.currentTarget as HTMLElement);
</script>

<template>
    <Factor :title="provider.label" :is-enabled="provider.isEnabled">
        <template #icon><ShieldCheckIcon class="size-4" /></template>
        <Button
            v-for="action in provider.actions ?? []"
            :key="action.name"
            type="button"
            :variant="action.color === 'danger' ? 'destructive' : 'outline'"
            :disabled="runner.running.value === endpoint(action)"
            @click="(event: MouseEvent) => run(action, event)"
        >
            <Icon v-if="action.icon" :name="action.icon" />
            {{ action.label }}
        </Button>
        <component :is="runner.modal" />
    </Factor>
</template>
