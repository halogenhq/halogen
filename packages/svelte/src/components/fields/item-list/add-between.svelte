<script lang="ts">
    import PlusIcon from '@lucide/svelte/icons/plus';
    import ItemButton from '@/components/fields/item-button.svelte';

    // Named after the item that it follows.
    let { label, onclick }: { label: string; onclick: () => void } = $props();
</script>

<div class="flex justify-center pt-3">
    <ItemButton {label} {onclick}><PlusIcon /></ItemButton>
</div>
