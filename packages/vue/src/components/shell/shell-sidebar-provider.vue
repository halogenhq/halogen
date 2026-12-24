<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { useIsSidePanelOpen } from '@/components/patterns/side-panel';
import { SidebarProvider } from '@/components/ui/sidebar';
import { usePanel } from '@/lib/panel-context';
import { useIsBelow } from '@/lib/use-breakpoint';

// Below `xl` the page would keep less than 480 px between the open sidebar and a docked side panel, so the sidebar
// collapses while the panel is open, and comes back as the user left it once the panel closes. Opening it meanwhile is
// the user's choice, which stands.
const panel = usePanel();
const chosenOpen = ref(!panel.value.sidebar?.isCollapsed);
const isCrowded = useIsBelow('xl');
const isPanelOpen = useIsSidePanelOpen();
const isKept = ref(false);
watch(isPanelOpen, (open) => {
    if (!open) isKept.value = false;
});
const yields = computed(
    () => isPanelOpen.value && isCrowded.value && !isKept.value && panel.value.sidebar?.collapsible !== 'none',
);

function choose(open: boolean) {
    chosenOpen.value = open;
    isKept.value = isPanelOpen.value;
}
</script>

<template>
    <SidebarProvider :open="chosenOpen && !yields" @update:open="choose"><slot /></SidebarProvider>
</template>
