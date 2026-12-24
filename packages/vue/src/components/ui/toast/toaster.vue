<script setup lang="ts">
import Toast from './toast.vue';
import ToastAction from './toast-action.vue';
import ToastClose from './toast-close.vue';
import ToastContent from './toast-content.vue';
import ToastDescription from './toast-description.vue';
import ToastIcon from './toast-icon.vue';
import ToastRegion from './toast-region.vue';
import ToastTitle from './toast-title.vue';

defineOptions({ inheritAttrs: false });
</script>

<template>
    <slot />
    <ToastRegion v-bind="$attrs">
        <template #default="{ toast }">
            <Toast>
                <ToastContent>
                    <ToastIcon :type="toast.type" />
                    <div class="flex min-w-0 flex-1 flex-col gap-1">
                        <ToastTitle />
                        <ToastDescription />
                    </div>
                    <ToastAction />
                    <ToastClose />
                </ToastContent>
            </Toast>
        </template>
    </ToastRegion>
</template>
