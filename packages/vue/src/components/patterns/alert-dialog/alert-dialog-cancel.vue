<script setup lang="ts">
import { Button } from '@/components/patterns/button';
import { AlertDialogCancel as RegistryAlertDialogCancel } from '@/components/ui/alert-dialog';
</script>

<template>
    <RegistryAlertDialogCancel>
        <template #render="{ props, children }">
            <Button variant="outline" v-bind="props"><component :is="children" /></Button>
        </template>
        <slot />
    </RegistryAlertDialogCancel>
</template>
