<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { useIsSidePanelOpen } from '@/components/patterns/side-panel';
import { SidebarProvider } from '@/components/ui/sidebar';
import { usePanel } from '@/lib/panel-context';
import { useIsBelow } from '@/lib/use-breakpoint';

// Below `xl` the sidebar starts as its icons, which leaves a table its columns, until the user opens it. There the page
// would also keep less than 480 px between the open sidebar and a docked side panel, so the sidebar collapses while the
// panel is open, and comes back as the user left it once the panel closes. Opening it meanwhile is the user's choice,
// which stands.
const panel = usePanel();
const isCollapsed = panel.value.sidebar?.isCollapsed;
const choice = ref(isCollapsed == null ? null : !isCollapsed);
const isCrowded = useIsBelow('xl');
const isPanelOpen = useIsSidePanelOpen();
const isKept = ref(false);
watch(isPanelOpen, (open) => {
    if (!open) isKept.value = false;
});
const isOpen = computed(
    () => choice.value ?? !(isCrowded.value && (panel.value.sidebar?.collapsible ?? 'icon') === 'icon'),
);
const yields = computed(
    () => isPanelOpen.value && isCrowded.value && !isKept.value && panel.value.sidebar?.collapsible !== 'none',
);

function choose(open: boolean) {
    choice.value = open;
    isKept.value = isPanelOpen.value;
}
</script>

<template>
    <SidebarProvider :open="isOpen && !yields" @update:open="choose"><slot /></SidebarProvider>
</template>
