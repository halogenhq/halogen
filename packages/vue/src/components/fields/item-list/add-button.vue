<script setup lang="ts">
import { PlusIcon } from '@lucide/vue';
import { Button } from '@/components/patterns/button';
</script>

<template>
    <Button type="button" variant="outline" size="sm" class="w-fit" data-item-add="">
        <PlusIcon aria-hidden="true" data-icon="inline-start" />
        <slot />
    </Button>
</template>
