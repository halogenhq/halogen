<script lang="ts">
    import SteppedWizard from './stepped-wizard.svelte';
    import type { WizardProps } from './props';

    // "Next" opens the next step once the server finds the step's fields valid. A step past those the user reached is
    // `aria-disabled`, so that the arrows still reach it. The View page shows every step under one another as sections,
    // apart by a hairline, since nothing there is filled in.
    let props: WizardProps = $props();
    const id = $props.id();
</script>

{#if props.operation === 'view'}
    <div class="flex flex-col divide-y divide-border">
        {#each props.steps as { step } (step.key)}
            <section aria-labelledby={`${id}-${step.key}`} class="flex flex-col gap-6 py-6 first:pt-0 last:pb-0">
                <div>
                    <h2 id={`${id}-${step.key}`} class="text-base font-medium">{step.label}</h2>
                    {#if step.description}
                        <p class="mt-0.5 text-sm text-muted-foreground">{step.description}</p>
                    {/if}
                </div>
                {@render props.step(step)}
            </section>
        {/each}
    </div>
{:else}
    <SteppedWizard {...props} />
{/if}
