<script setup lang="ts">
import type { ImageEntry } from '@halogenhq/core';
import { ImageValue, NARROW_VALUES } from '@/components/columns/image-column';
import { cn } from '@/lib/cn';

const { component, value } = defineProps<{ component: ImageEntry; value: unknown }>();
</script>

<template>
    <div :class="cn('flex text-sm', NARROW_VALUES)">
        <ImageValue :format="component" :value="value" :size="128" captions :placeholder="component.placeholder" />
    </div>
</template>
