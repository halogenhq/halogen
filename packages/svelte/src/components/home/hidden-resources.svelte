<script lang="ts">
    import { hiddenResourceText, type HiddenResource } from '@halogenhq/core';
    import EyeOffIcon from '@lucide/svelte/icons/eye-off';
    import { Item, ItemContent, ItemMedia } from '@/components/ui/item';
    import { useTranslator } from '@/lib/i18n';

    let { resources }: { resources: HiddenResource[] } = $props();
    const t = useTranslator();
</script>

<Item variant="outline" class="flex-nowrap items-start bg-card px-4">
    <ItemMedia variant="icon" class="h-lh text-muted-foreground"><EyeOffIcon aria-hidden="true" /></ItemMedia>
    <ItemContent role="list" class="min-w-0">
        {#each resources as resource, index (index)}
            {@const [before, after] = hiddenResourceText(t, resource)}
            <p role="listitem" class="wrap-anywhere">
                {before}<code class="font-mono">{resource.policyMethod}</code>{after}
            </p>
        {/each}
    </ItemContent>
</Item>
