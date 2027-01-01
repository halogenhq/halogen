<script setup lang="ts">
import { afterVisits, type RevealedValues } from '@halogenhq/core';
import { usePage } from '@inertiajs/vue3';
import { onMounted, ref, shallowRef, watch } from 'vue';
import CopyOnce from '@/components/copy-once.vue';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { useTranslator } from '@/lib/i18n';

// The values that an action's run reveals, over the page that the run comes back to once its modal has given the focus
// back. Neither clicking away nor a reload that carries no flash closes the dialog, since the server never shows them
// again.
const page = usePage();
const t = useTranslator();
const revealed = shallowRef<RevealedValues>();
const open = ref(false);

function show(flashed: RevealedValues | undefined) {
    if (!flashed) return;
    void afterVisits().then(() => {
        revealed.value = flashed;
        open.value = true;
    });
}
onMounted(() => show(page.flash?.revealedValues));
watch(() => page.flash?.revealedValues, show);
</script>

<template>
    <ResponsiveDialog v-if="revealed" :open="open" :close-on-outside-press="false">
        <ResponsiveDialogContent :show-close-button="false">
            <CopyOnce
                :title="revealed.title"
                :description="revealed.description ?? t('actions.reveal.copy_once')"
                :values="revealed.values"
                @done="open = false"
            />
        </ResponsiveDialogContent>
    </ResponsiveDialog>
</template>
