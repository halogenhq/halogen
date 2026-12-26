<script lang="ts">
import { lazyPart } from '@/lib/lazy';

const PasswordConfirmationDialog = lazyPart(() => import('@/components/password-confirmation-dialog.vue'));
</script>

<script setup lang="ts">
import { getConfirmation, subscribeToConfirmation } from '@halogenhq/core/password-confirmation';
import PartSuspense from '@/components/suspense.vue';
import { useSnapshot } from '@/lib/use-snapshot';

// Beside the page, since any action of it may ask, over whatever is open.
const asked = useSnapshot({ subscribe: subscribeToConfirmation, getSnapshot: getConfirmation }, (shown) => shown);
</script>

<template>
    <PartSuspense v-if="asked">
        <PasswordConfirmationDialog
            :open="asked.open"
            :confirmation="asked.confirmation"
            :panel-path="asked.panelPath"
            :loading="asked.loading"
        />
    </PartSuspense>
</template>
