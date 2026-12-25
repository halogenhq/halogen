<script lang="ts">
// Starts the name of an icon of the host's asset module.
const CUSTOM = 'custom:';
</script>

<script setup lang="ts">
import { iconNode, reportUndrawnIcon, type Icon as IconName } from '@halogenhq/core';
import { registeredIcon, type IconNode } from '@halogenhq/core/registry';
import { Icon as NodeIcon } from '@lucide/vue';
import { watchPostEffect } from 'vue';
import { useIsHydrated } from '@/lib/use-hydrated';

// An icon is drawn from the server's drawing, lucide's or an icon set's, and a host's as lucide draws its own. A name
// without a drawing shows the `missing` slot, or keeps the icon's place empty and is reported.
const { name } = defineProps<{ name: IconName }>();
const slots = defineSlots<{ missing?(): unknown }>();

const hydrated = useIsHydrated();

// The server runs no asset module, so the browser draws a host's icons.
const drawing = (): IconNode | undefined => {
    const kept = iconNode(name);
    if (kept || !name.startsWith(CUSTOM)) return kept;
    return hydrated.value ? registeredIcon(name.slice(CUSTOM.length)) : undefined;
};

watchPostEffect(() => {
    if (hydrated.value && !slots.missing && !drawing()) reportUndrawnIcon(name);
});
</script>

<template>
    <NodeIcon v-if="name.startsWith(CUSTOM) && drawing()" :icon="{ node: drawing()! }" aria-hidden="true" />
    <!-- Lucide takes the name for the class that its own components have. -->
    <NodeIcon v-else-if="drawing()" :icon="{ name, node: drawing()! }" />
    <slot v-else-if="hydrated || !name.startsWith(CUSTOM)" name="missing">
        <svg aria-hidden="true" width="24" height="24" />
    </slot>
    <svg v-else aria-hidden="true" width="24" height="24" />
</template>
