<script setup lang="ts">
import { Button } from '@ui-sdk/vue/button';
import { SECONDARY } from './secondary';
</script>

<template>
    <Button type="button" :class="SECONDARY"><slot /></Button>
</template>
