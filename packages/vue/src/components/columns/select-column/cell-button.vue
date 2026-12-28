<script setup lang="ts">
import { Button } from '@/components/patterns/button';
</script>

<!-- A column of selects would be a column of boxes, so a cell's trigger is a ghost button that starts its text where the
    cells of the other columns do. -->
<template>
    <Button variant="ghost" class="-ms-2.75 h-7 justify-between font-normal">
        <slot />
    </Button>
</template>
