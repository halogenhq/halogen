<script lang="ts">
    // The detail has a column of its own at the row's end, so that the details of the rows line up whatever their
    // labels' lengths.
    let { title, detail }: { title: string; detail?: string } = $props();
</script>

<span class="min-w-0 flex-1 truncate">{title}</span>
{#if detail}<span class="w-1/3 shrink-0 truncate text-end text-xs text-muted-foreground">{detail}</span>{/if}
