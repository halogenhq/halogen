<script lang="ts">
import type { IconNode } from '@halogenhq/core/registry';

// Starts the name of an icon of the host's asset module.
const CUSTOM = 'custom:';

// Lucide's drawings that no response carried, such as one that only a host's component names, each from its own module
// and once for the session.
const lucide = new Map<string, Promise<IconNode>>();

function lucideNode(name: string): Promise<IconNode> {
    let loading = lucide.get(name);
    if (!loading) {
        loading = import(`@lucide/vue/dist/esm/icons/${name}.mjs`).then(
            (module: { __iconData: { node: IconNode } }) => module.__iconData.node,
        );
        lucide.set(name, loading);
        loading.catch(() => lucide.delete(name));
    }
    return loading;
}
</script>

<script setup lang="ts">
import { iconNode, type Icon as IconName } from '@halogenhq/core';
import { registeredIcon } from '@halogenhq/core/registry';
import { Icon as NodeIcon } from '@lucide/vue';
import { shallowRef, watchPostEffect } from 'vue';
import { useIsHydrated } from '@/lib/use-hydrated';

// An icon is drawn from the server's drawing, lucide's or an icon set's, and a host's as lucide draws its own, with its
// place empty, or its `missing` slot in it, when no asset module registers it or lucide has no such icon. A name that no response carried the drawing of, such as one that only
// a host's component gives, loads in the browser, and its place keeps the icon's size meanwhile.
const { name } = defineProps<{ name: IconName }>();

const hydrated = useIsHydrated();
const loaded = shallowRef<{ name: string; node?: IconNode }>();

// The server runs no asset module, so the browser draws a host's icons.
const drawing = (): IconNode | undefined => {
    const kept = iconNode(name);
    if (kept) return kept;
    if (name.startsWith(CUSTOM)) return hydrated.value ? registeredIcon(name.slice(CUSTOM.length)) : undefined;
    return loaded.value?.name === name ? loaded.value.node : undefined;
};

watchPostEffect(() => {
    const wanted = name;
    if (wanted.startsWith(CUSTOM) || iconNode(wanted)) return;
    void lucideNode(wanted).then(
        (node) => (loaded.value = { name: wanted, node }),
        () => (loaded.value = { name: wanted }),
    );
});
</script>

<template>
    <NodeIcon v-if="name.startsWith(CUSTOM) && drawing()" :icon="{ node: drawing()! }" aria-hidden="true" />
    <!-- Lucide takes the name for the class that its own components have. -->
    <NodeIcon v-else-if="drawing()" :icon="{ name, node: drawing()! }" />
    <slot v-else-if="hydrated && (name.startsWith(CUSTOM) || loaded?.name === name)" name="missing">
        <svg aria-hidden="true" width="24" height="24" />
    </slot>
    <svg v-else aria-hidden="true" width="24" height="24" />
</template>
