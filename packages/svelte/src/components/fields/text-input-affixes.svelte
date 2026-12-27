<script lang="ts">
    import type { TextInput } from '@halogenhq/core';
    import type { currencyAffix } from '@halogenhq/core/number-input';
    import CopyIcon from '@lucide/svelte/icons/copy';
    import EyeIcon from '@lucide/svelte/icons/eye';
    import EyeOffIcon from '@lucide/svelte/icons/eye-off';
    import { PasswordInputToggle } from '@ui-sdk/svelte/password-input';
    import { InsideLabel } from '@/components/fields/field-label';
    import { AffixActions } from '@/components/fields/form-actions';
    import Icon from '@/components/icon.svelte';
    import { InputGroupAddon, InputGroupButton, InputGroupText } from '@/components/ui/input-group';
    import { copyText } from '@/lib/clipboard';
    import { useTranslator } from '@/lib/i18n';

    let {
        component,
        id,
        labelInside,
        symbol,
        copied,
    }: {
        component: TextInput;
        id: string;
        labelInside: boolean;
        symbol?: ReturnType<typeof currencyAffix>;
        // The text that the copy button takes.
        copied?: string;
    } = $props();
    const t = useTranslator();
    const prefix = $derived(symbol?.side === 'start' ? symbol.symbol : component.prefix);
    const suffix = $derived(symbol?.side === 'end' ? symbol.symbol : component.suffix);
    const revealable = $derived(component.type === 'password' && component.revealable);
</script>

{#if labelInside}<InsideLabel {id} label={component.label} />{/if}
{#if prefix || component.prefixIcon}
    <InputGroupAddon align="inline-start">
        {#if prefix}<InputGroupText><bdi>{prefix}</bdi></InputGroupText>{/if}
        {#if component.prefixIcon}<Icon name={component.prefixIcon} aria-hidden="true" />{/if}
    </InputGroupAddon>
{/if}
<AffixActions actions={component.prefixActions} align="inline-start" />
{#if suffix || component.suffixIcon || revealable || copied}
    <InputGroupAddon align="inline-end">
        {#if component.suffixIcon}<Icon name={component.suffixIcon} aria-hidden="true" />{/if}
        {#if suffix}<InputGroupText><bdi>{suffix}</bdi></InputGroupText>{/if}
        {#if copied}
            <InputGroupButton
                size="icon-xs"
                aria-label={t('table.copy', { label: component.label })}
                onclick={() => copyText(copied, t)}
            >
                <CopyIcon />
            </InputGroupButton>
        {/if}
        {#if revealable}
            <PasswordInputToggle aria-label={t('forms.fields.password.show')}>
                {#snippet render({ props, state })}
                    <InputGroupButton {...props} size="icon-xs">
                        {#if state.visible}<EyeOffIcon />{:else}<EyeIcon />{/if}
                    </InputGroupButton>
                {/snippet}
            </PasswordInputToggle>
        {/if}
    </InputGroupAddon>
{/if}
<AffixActions actions={component.suffixActions} align="inline-end" />
