<script setup lang="ts">
import { XIcon } from '@lucide/vue';
import { Button } from '@/components/patterns/button';
import { DialogClose, DialogContent } from '@/components/ui/dialog';
import { useTranslator } from '@/lib/i18n';

// The registry's close button says "Close" in English, so this one takes the panel's language.
const { showCloseButton = true } = defineProps<{ showCloseButton?: boolean }>();
const t = useTranslator();
</script>

<template>
    <DialogContent data-halogen-modal="" :show-close-button="false">
        <template v-if="$slots.render" #render="scope">
            <slot name="render" v-bind="scope" />
        </template>
        <template #default="scope">
            <slot v-bind="scope" />
            <!-- Where the sheet's close sits, on a heading's first line. -->
            <DialogClose v-if="showCloseButton" :aria-label="t('layout.close')">
                <template #render="{ props, children }">
                    <Button variant="ghost" size="icon-sm" class="absolute end-3 top-3" v-bind="props">
                        <component :is="children" />
                    </Button>
                </template>
                <XIcon aria-hidden="true" />
            </DialogClose>
        </template>
    </DialogContent>
</template>
