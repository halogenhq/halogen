<script lang="ts">
    import {
        afterVisits,
        fieldErrors,
        isConfirmationRequired,
        requestJson,
        type CreatedAccessToken,
        type NewAccessTokenOptions,
    } from '@halogenhq/core';
    import { confirmFirst } from '@halogenhq/core/password-confirmation';
    import { scopeText } from '@halogenhq/core/ai-access';
    import { router } from '@inertiajs/svelte';
    import { untrack } from 'svelte';
    import { RequiredMark } from '@/components/fields/field-label';
    import { Narrowing, RadioChoice, toggled } from '@/components/narrowing';
    import { Button } from '@/components/patterns/button';
    import SubmitButton from '@/components/submit-button.svelte';
    import { Checkbox } from '@/components/ui/checkbox';
    import { DialogClose, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
    import {
        Field,
        FieldDescription,
        FieldError,
        FieldGroup,
        FieldLabel,
        FieldLegend,
        FieldSet,
    } from '@/components/ui/field';
    import { Input } from '@/components/ui/input';
    import { RadioGroup } from '@/components/ui/radio-group';
    import { useTranslator } from '@/lib/i18n';
    import { toast } from '@/lib/toast';
    import CreatedToken from './created-token.svelte';

    // The answer alone holds the token, which the modal shows once. The confirm page returns here with the modal open
    // again.
    let {
        url,
        options,
        pending = $bindable(),
        onDone,
    }: {
        url: string;
        options: NewAccessTokenOptions;
        // While it is, the modal stays, as it alone shows the token.
        pending: boolean;
        onDone: () => void;
    } = $props();
    const t = useTranslator();
    const id = $props.id();
    let name = $state('');
    let scopes = $state.raw(untrack(() => (options.scopes.includes('read') ? ['read'] : [])));
    // The slugs and the keys that the user picks, or `null` for all of them.
    let resources = $state.raw<string[] | null>(null);
    let tenants = $state.raw<string[] | null>(null);
    let days = $state(untrack(() => String(options.defaultExpiresInDays)));
    let errors = $state.raw<Record<string, string>>({});
    let created = $state.raw<CreatedAccessToken>();

    function submit(event: SubmitEvent) {
        event.preventDefault();
        event.stopPropagation();
        errors = {
            ...(resources?.length === 0 && { resources: t('ai.tokens.resources_required') }),
            ...(tenants?.length === 0 && { tenants: t('ai.tokens.tenants_required') }),
        };
        if (Object.keys(errors).length > 0) return;
        const onWaiting = (waiting: boolean) => (pending = waiting);
        confirmFirst({ requiresPasswordConfirmation: true }, create, { onWaiting });
    }

    async function create() {
        pending = true;
        await afterVisits();
        try {
            created = await requestJson<CreatedAccessToken>({
                method: 'post',
                url,
                data: {
                    name,
                    scopes,
                    resources: resources ?? [],
                    tenants: tenants ?? [],
                    expiresInDays: Number(days),
                },
            });
            // The list shows the new token behind the modal, which keeps its plain text out of the page's props.
            router.reload({ only: ['aiAccess'] });
        } catch (failure) {
            if (isConfirmationRequired(failure)) return void router.visit(options.confirmUrl);
            const invalid = fieldErrors(failure);
            if (invalid) errors = invalid;
            else void toast({ status: 'danger', title: t('ai.tokens.failed') });
        } finally {
            pending = false;
        }
    }
</script>

{#if created}
    <CreatedToken {created} {onDone} />
{:else}
    <DialogHeader><DialogTitle>{t('ai.tokens.new')}</DialogTitle></DialogHeader>
    <form novalidate onsubmit={submit}>
        <FieldGroup>
            <Field data-invalid={!!errors.name}>
                <span class="flex items-baseline">
                    <FieldLabel for={`${id}-name`}>{t('ai.tokens.name')}</FieldLabel>
                    <RequiredMark />
                </span>
                <Input
                    id={`${id}-name`}
                    bind:value={name}
                    maxlength={255}
                    required
                    aria-invalid={!!errors.name}
                    aria-describedby={`${id}-name-hint`}
                />
                <FieldDescription id={`${id}-name-hint`}>{t('ai.tokens.name_hint')}</FieldDescription>
                {#if errors.name}<FieldError>{errors.name}</FieldError>{/if}
            </Field>
            <FieldSet data-invalid={!!errors.scopes}>
                <FieldLegend variant="label">{t('ai.tokens.scopes')}</FieldLegend>
                {#each options.scopes as scope (scope)}
                    <Field orientation="horizontal">
                        <Checkbox
                            id={`${id}-scope-${scope}`}
                            bind:checked={
                                () => scopes.includes(scope), (on) => (scopes = toggled(scopes, scope, on === true))
                            }
                        />
                        <FieldLabel for={`${id}-scope-${scope}`} class="font-normal">{scopeText(t, scope)}</FieldLabel>
                    </Field>
                {/each}
                {#if errors.scopes}<FieldError>{errors.scopes}</FieldError>{/if}
            </FieldSet>
            <Narrowing
                id={`${id}-resource`}
                bind:chosen={resources}
                legend={t('ai.tokens.resources')}
                all={t('ai.all_resources')}
                some={t('ai.tokens.chosen_resources')}
                options={options.resources}
                error={errors.resources}
            />
            {#if options.tenants?.length}
                <Narrowing
                    id={`${id}-tenant`}
                    bind:chosen={tenants}
                    legend={t('ai.tokens.tenants')}
                    all={t('ai.tokens.all_tenants')}
                    some={t('ai.tokens.chosen_tenants')}
                    options={options.tenants}
                    error={errors.tenants}
                />
            {/if}
            <FieldSet data-invalid={!!errors.expiresInDays}>
                <FieldLegend id={`${id}-expiry`} variant="label">{t('ai.tokens.expiry')}</FieldLegend>
                <RadioGroup
                    bind:value={() => days, (value) => (days = String(value))}
                    aria-labelledby={`${id}-expiry`}
                    class="flex flex-wrap gap-x-6 gap-y-3"
                >
                    {#each options.expiresInDays as count (count)}
                        <RadioChoice
                            id={`${id}-days-${count}`}
                            value={String(count)}
                            label={t('ai.tokens.days', { count })}
                        />
                    {/each}
                </RadioGroup>
                {#if errors.expiresInDays}<FieldError>{errors.expiresInDays}</FieldError>{/if}
            </FieldSet>
            <DialogFooter>
                <DialogClose>
                    {#snippet render({ props })}
                        <Button type="button" variant="outline" disabled={pending} {...props}>
                            {t('actions.cancel')}
                        </Button>
                    {/snippet}
                </DialogClose>
                <SubmitButton {pending}>{t('ai.tokens.create')}</SubmitButton>
            </DialogFooter>
        </FieldGroup>
    </form>
{/if}
