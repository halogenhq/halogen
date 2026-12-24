<script lang="ts">
    import EyeIcon from '@lucide/svelte/icons/eye';
    import EyeOffIcon from '@lucide/svelte/icons/eye-off';
    import type { HTMLInputAttributes } from 'svelte/elements';
    import { Input } from '@/components/ui/input';
    import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from '@/components/ui/input-group';
    import { useTranslator } from '@/lib/i18n';

    let {
        revealable,
        ...props
    }: Pick<HTMLInputAttributes, 'id' | 'name' | 'autocomplete' | 'aria-invalid'> & {
        required?: boolean;
        revealable: boolean;
    } = $props();
    const t = useTranslator();
    let revealed = $state(false);
</script>

{#if revealable}
    <InputGroup>
        <InputGroupInput type={revealed ? 'text' : 'password'} {...props} />
        <InputGroupAddon align="inline-end">
            <InputGroupButton
                size="icon-xs"
                aria-label={t(revealed ? 'forms.fields.password.hide' : 'forms.fields.password.show')}
                aria-controls={props.id}
                aria-pressed={revealed}
                onclick={() => (revealed = !revealed)}
            >
                {#if revealed}<EyeOffIcon />{:else}<EyeIcon />{/if}
            </InputGroupButton>
        </InputGroupAddon>
    </InputGroup>
{:else}
    <Input type="password" {...props} />
{/if}
