<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, provide, readonly, ref, type HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';
import { useIsMobile } from '@/lib/use-mobile';
import { SIDEBAR_CONTEXT } from './context';

const SIDEBAR_COOKIE_NAME = 'sidebar_state';
const SIDEBAR_COOKIE_MAX_AGE = 60 * 60 * 24 * 7;
const SIDEBAR_WIDTH = '16rem';
const SIDEBAR_WIDTH_ICON = '3rem';
const SIDEBAR_KEYBOARD_SHORTCUT = 'b';

const {
    defaultOpen = true,
    open: openProp = undefined,
    class: className,
} = defineProps<{
    defaultOpen?: boolean;
    open?: boolean;
    class?: HTMLAttributes['class'];
}>();
const emit = defineEmits<{ 'update:open': [open: boolean] }>();

const isMobile = useIsMobile();
const openMobile = ref(false);
const internalOpen = ref(defaultOpen);
const open = computed(() => openProp ?? internalOpen.value);
const state = computed(() => (open.value ? 'expanded' : 'collapsed'));

function setOpen(value: boolean) {
    internalOpen.value = value;
    emit('update:open', value);
    document.cookie = `${SIDEBAR_COOKIE_NAME}=${value}; path=/; max-age=${SIDEBAR_COOKIE_MAX_AGE}`;
}

function setOpenMobile(value: boolean) {
    openMobile.value = value;
}

function toggleSidebar() {
    if (isMobile.value) {
        setOpenMobile(!openMobile.value);
    } else {
        setOpen(!open.value);
    }
}

function onKeyDown(event: KeyboardEvent) {
    if (event.key === SIDEBAR_KEYBOARD_SHORTCUT && (event.metaKey || event.ctrlKey)) {
        event.preventDefault();
        toggleSidebar();
    }
}

onMounted(() => window.addEventListener('keydown', onKeyDown));
onBeforeUnmount(() => window.removeEventListener('keydown', onKeyDown));

provide(SIDEBAR_CONTEXT, {
    state,
    open,
    setOpen,
    isMobile,
    openMobile: readonly(openMobile),
    setOpenMobile,
    toggleSidebar,
});

const classes = 'group/sidebar-wrapper flex min-h-svh w-full has-data-[variant=inset]:bg-sidebar';
</script>

<template>
    <div
        data-slot="sidebar-wrapper"
        :style="{ '--sidebar-width': SIDEBAR_WIDTH, '--sidebar-width-icon': SIDEBAR_WIDTH_ICON }"
        :class="cn(classes, className)"
    >
        <slot />
    </div>
</template>
