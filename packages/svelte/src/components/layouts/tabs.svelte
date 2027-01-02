<script lang="ts">
    import { SectionBody, SectionCard } from '@/components/patterns/section';
    import TabsSet, { type TabsProps } from './tabs-set.svelte';

    let props: TabsProps = $props();
</script>

{#if props.component.contained ?? true}
    <SectionCard>
        <SectionBody><TabsSet {...props} contained /></SectionBody>
    </SectionCard>
{:else}
    <TabsSet {...props} />
{/if}
