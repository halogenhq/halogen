<script lang="ts">
    import type { Listed } from './listed';
    import Shortcut from './shortcut.svelte';

    let {
        heading,
        bindings,
        onRow,
    }: {
        heading: string;
        bindings: Listed[];
        // Says where a record's own shortcut runs.
        onRow?: string;
    } = $props();
    const id = $props.id();
</script>

<section aria-labelledby={id} class="flex flex-col gap-1">
    <h3 {id} class="text-xs font-medium text-muted-foreground">{heading}</h3>
    <dl class="flex flex-col">
        {#each bindings as binding (binding.id)}
            <div class="flex min-h-8 items-center justify-between gap-4 border-b border-border last:border-b-0">
                <dt class="flex flex-col">
                    {binding.label}
                    {#if binding.onRow}<span class="text-xs text-muted-foreground">{onRow}</span>{/if}
                </dt>
                <dd>
                    <span class="flex flex-wrap justify-end gap-2">
                        {#each binding.keys.split(' ') as keys (keys)}<Shortcut binding={keys} />{/each}
                    </span>
                </dd>
            </div>
        {/each}
    </dl>
</section>
