<script setup lang="ts">
import { Tip } from '@/components/patterns/tip';

defineOptions({ inheritAttrs: false });

// The value alone without a text. Inside a link (`inLink`), the value itself shows the tooltip, since a link holds no
// button.
const { text, type, inLink } = defineProps<{
    text: string | null | undefined;
    type?: 'label' | 'description';
    inLink?: boolean;
}>();
</script>

<template>
    <Tip v-if="text" :text="text" :type="type" v-bind="$attrs">
        <template v-if="inLink" #render="{ props, children }">
            <span v-bind="props"><component :is="children" /></span>
        </template>
        <slot />
    </Tip>
    <slot v-else />
</template>
