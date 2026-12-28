<script module lang="ts">
    const DOT = ' · ';
</script>

<script lang="ts">
    import { announce } from '@ui-sdk/core';
    import { Stepper, StepperItem, StepperList, StepperTrigger } from '@ui-sdk/svelte/stepper';
    import { getContext, untrack } from 'svelte';
    import FormActionsBar from '@/components/form/form-actions-bar.svelte';
    import Portal from '@/components/portal.svelte';
    import { Button } from '@/components/patterns/button';
    import SubmitButton from '@/components/submit-button.svelte';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';
    import { useFocusFirstError } from '@/lib/use-focus-first-error.svelte';
    import { useQueryKey } from '@/lib/use-query-key.svelte';
    import { WIZARD_ACTIONS, type WizardActions } from '../wizard-actions';
    import type { WizardProps } from './props';
    import StepMark from './step-mark.svelte';

    let { component, operation, steps, step: content, validate, validating, processing }: WizardProps = $props();
    const t = useTranslator();
    const phone = useIsBelow(() => 'sm');
    const actions = getContext<WizardActions | undefined>(WIZARD_ACTIONS);

    const keys = $derived(steps.map(({ step }) => step.key));
    const start = untrack(() =>
        component.startStep && keys.includes(component.startStep) ? component.startStep : keys[0],
    );
    let own = $state(start);
    const queried = actions?.local ? undefined : useQueryKey('step', () => keys, { fallback: start });
    const open = $derived(queried ? queried.open : keys.includes(own) ? own : keys[0]);
    const setOpen = (key: string) => (queried ? queried.setOpen(key) : (own = key));
    const index = $derived(Math.max(0, keys.indexOf(open)));
    const current = $derived(steps[index]);

    let reached = $state(untrack(() => ((component.skippableOn ?? []).includes(operation) ? steps.length - 1 : index)));
    // Whether "Next" waits for the server's check of the step, whose errors then take the focus as a save's do.
    let checking = $state(false);
    let body = $state<HTMLElement>();
    useFocusFirstError(
        () => body,
        () => checking && validating,
        () => current.errors > 0,
    );
    $effect(() => {
        if (!validating) untrack(() => (checking = false));
    });

    // A step takes its fields with it, and the first and the last one a button of the footer, so the focus that one of
    // them held goes to the step that opens.
    let last = untrack(() => open);
    $effect(() => {
        if (open === last) return;
        last = open;
        if (document.activeElement === document.body) body?.focus();
    });

    let wasProcessing = untrack(() => processing);
    $effect(() => {
        const ended = wasProcessing && !processing;
        wasProcessing = processing;
        if (!ended) return;
        untrack(() => {
            const failing = steps.findIndex(({ errors }) => errors > 0);
            if (failing >= 0 && current.errors === 0) setOpen(keys[failing]);
        });
    });

    function go(to: number) {
        setOpen(keys[to]);
        reached = Math.max(reached, to);
        announce(t('forms.wizard.step', { current: to + 1, total: steps.length, label: steps[to].step.label }));
    }

    function next(event: MouseEvent) {
        event.preventDefault();
        const { fields } = current;
        if (fields.length === 0) return go(index + 1);
        checking = true;
        validate(fields, () => go(index + 1));
    }
</script>

{#snippet back()}
    {#if index > 0}
        <Button type="button" variant="outline" onclick={() => go(index - 1)}>{t('forms.wizard.back')}</Button>
    {/if}
{/snippet}

{#snippet forward()}
    {#if index === steps.length - 1}
        {@render actions?.submit(component.submitLabel ?? undefined)}
    {:else}
        <!-- The form's default button, so that Enter in a field goes to the next step rather than saving. -->
        <SubmitButton pending={validating} onclick={next}>{t('forms.wizard.next')}</SubmitButton>
    {/if}
{/snippet}

<div class="flex flex-col gap-6">
    <nav aria-label={t('forms.wizard.steps')}>
        <p class="text-sm font-medium @2xl:hidden">
            {t('forms.wizard.progress', { current: index + 1, total: steps.length })}<span
                class="text-muted-foreground"
            >
                {DOT}{current.step.label}
            </span>
        </p>
        <!-- The steps align at their tops, and each connector at the marks' middle, so that a step's errors under its
        label never move the row. -->
        <Stepper linear={false} loop={false} value={open} onValueChange={(key) => go(keys.indexOf(key!))}>
            {#snippet render({ props })}
                <StepperList {...props} class="hidden items-start gap-3 @2xl:flex">
                    {#each steps as { step, errors }, position (step.key)}
                        {#if position > 0}<li aria-hidden="true" class="mt-4 h-px min-w-4 flex-1 bg-border"></li>{/if}
                        <StepperItem value={step.key} disabled={position > reached} class="min-w-0">
                            <StepperTrigger
                                class="flex max-w-full min-w-0 items-center gap-2 rounded-md text-start focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring aria-disabled:cursor-default"
                            >
                                <StepMark {step} wizard={component} {position} {index} {errors} />
                                <span class="flex min-w-0 flex-col">
                                    <span
                                        class={cn(
                                            'truncate text-sm font-medium',
                                            position > index && 'text-muted-foreground',
                                        )}
                                    >
                                        {step.label}
                                    </span>
                                    {#if step.description}
                                        <span class="truncate text-xs text-muted-foreground">{step.description}</span>
                                    {/if}
                                    {#if errors > 0}
                                        <span class="text-xs text-destructive">
                                            {t('forms.layouts.errors', { count: errors })}
                                        </span>
                                    {/if}
                                </span>
                            </StepperTrigger>
                        </StepperItem>
                    {/each}
                </StepperList>
            {/snippet}
        </Stepper>
    </nav>
    {#key open}
        <div bind:this={body} role="group" aria-label={current.step.label} tabindex="-1" class="outline-none">
            {@render content(current.step)}
        </div>
    {/key}
    {#if actions?.footer === undefined}
        <!-- On a desk the bar would be a card in the form's own. -->
        <FormActionsBar sticky={phone.current}>
            {@render forward()}
            {@render back()}
            {@render actions?.cancel()}
        </FormActionsBar>
    {:else}
        <!-- The footer is in the same form, so Enter in a field still presses the wizard's button. -->
        <Portal to={actions.footer}>
            {@render actions.cancel()}
            {@render back()}
            {@render forward()}
        </Portal>
    {/if}
</div>
