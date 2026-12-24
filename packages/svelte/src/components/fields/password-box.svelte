<script lang="ts">
    import { PasswordInput, PasswordInputControl } from '@ui-sdk/svelte/password-input';
    import type { Snippet } from 'svelte';
    import type { HTMLInputAttributes } from 'svelte/elements';
    import { InputGroup } from '@/components/ui/input-group';
    import GroupControl from './group-control.svelte';

    // A revealable password is Password Input's: it holds the value and the field's state, and sets the input's type.
    let {
        value = $bindable(),
        name,
        required,
        control,
        class: className,
        onBlur,
        children: affixes,
    }: {
        value: string;
        name: string;
        required?: boolean;
        control: Omit<HTMLInputAttributes, 'type' | 'value' | 'disabled' | 'readonly'> & {
            id: string;
            disabled: boolean;
            readonly?: boolean;
        };
        class?: string;
        onBlur?: () => void;
        children: Snippet;
    } = $props();
</script>

<PasswordInput
    bind:value
    {name}
    {required}
    disabled={control.disabled}
    readOnly={control.readonly}
    autoComplete={control.autocomplete as 'new-password'}
    class={className}
>
    {#snippet render({ props, children, state })}
        <InputGroup {...props} aria-disabled={control.disabled || undefined}>{@render children?.(state)}</InputGroup>
    {/snippet}
    <PasswordInputControl
        id={control.id}
        placeholder={control.placeholder}
        maxlength={control.maxlength}
        minlength={control.minlength}
        aria-invalid={control['aria-invalid']}
        aria-describedby={control['aria-describedby']}
        onblur={onBlur}
    >
        {#snippet render({ props })}<GroupControl {...props} />{/snippet}
    </PasswordInputControl>
    {@render affixes()}
</PasswordInput>
