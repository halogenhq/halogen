<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { CopyIcon, DownloadIcon } from '@lucide/vue';
import { computed, ref, shallowRef, watch } from 'vue';
import { Button } from '@/components/patterns/button';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { copyText } from '@/lib/clipboard';
import { useTranslator } from '@/lib/i18n';

// Turning the authenticator app on, or replacing the codes, flashes them as `recoveryCodes`. Neither clicking away nor a
// reload that carries no flash, such as the navigation's badges right after the page, closes the dialog, since the
// server never shows them again.
const page = usePage();
const t = useTranslator();
const codes = shallowRef<string[]>([]);
const open = ref(false);
watch(
    () => page.flash?.recoveryCodes,
    (flashed) => {
        if (!flashed?.length) return;
        codes.value = flashed;
        open.value = true;
    },
    { immediate: true },
);
const text = computed(() => codes.value.join('\n'));

function download() {
    const url = URL.createObjectURL(new Blob([`${text.value}\n`], { type: 'text/plain' }));
    const link = document.createElement('a');
    link.href = url;
    link.download = 'recovery-codes.txt';
    link.click();
    URL.revokeObjectURL(url);
}
</script>

<template>
    <ResponsiveDialog v-if="codes.length > 0" :open="open" :close-on-outside-press="false">
        <ResponsiveDialogContent :show-close-button="false">
            <DialogHeader>
                <DialogTitle>{{ t('auth.multi_factor.recovery_codes.title') }}</DialogTitle>
                <DialogDescription>{{ t('auth.multi_factor.recovery_codes.description') }}</DialogDescription>
            </DialogHeader>
            <ul class="grid grid-cols-2 gap-2 rounded-md bg-muted p-4 font-mono text-sm">
                <li v-for="code in codes" :key="code"><bdi>{{ code }}</bdi></li>
            </ul>
            <DialogFooter>
                <Button variant="outline" @click="copyText(text, t)">
                    <CopyIcon data-icon="inline-start" aria-hidden="true" />
                    {{ t('auth.multi_factor.recovery_codes.copy') }}
                </Button>
                <Button variant="outline" @click="download">
                    <DownloadIcon data-icon="inline-start" aria-hidden="true" />
                    {{ t('auth.multi_factor.recovery_codes.download') }}
                </Button>
                <Button @click="open = false">{{ t('auth.multi_factor.recovery_codes.saved') }}</Button>
            </DialogFooter>
        </ResponsiveDialogContent>
    </ResponsiveDialog>
</template>
