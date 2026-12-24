<script setup lang="ts">
import type { CustomLayoutProps } from '@halogenhq/core';
import type { Component } from 'vue';

defineProps<CustomLayoutProps<{ currency: string }, Component>>();
</script>

<template>
    <div class="grid gap-4 border border-dashed p-4">
        <span>{{ component.props.currency }}</span>
        <component :is="field" v-for="(field, index) in slots" :key="index" />
    </div>
</template>
