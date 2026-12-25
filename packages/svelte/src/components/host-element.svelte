<script module lang="ts">
    // Svelte writes the names that it spreads on an element in lowercase, which `controlId` isn't, and sets a name that
    // the element has a setter for before it connects. So the element's class gets this one, which takes all the props.
    const PROPS = 'halogenprops';
    const given = new WeakMap<Element, Record<string, unknown>>();

    function takingProps(tag: string): string {
        const { prototype } = customElements.get(tag)!;
        if (PROPS in prototype) return tag;
        Object.defineProperty(prototype, PROPS, {
            set(this: HTMLElement, props: Record<string, unknown>) {
                const last = given.get(this) ?? {};
                given.set(this, props);
                for (const name of new Set([...Object.keys(last), ...Object.keys(props)])) {
                    if (!(name in last) || last[name] !== props[name]) Object.assign(this, { [name]: props[name] });
                }
            },
        });
        return tag;
    }
</script>

<script lang="ts">
    import { HALOGEN_CHANGE, HALOGEN_LAYOUT, takesForm, type HalogenLayoutDetail } from '@halogenhq/core';
    import { defineHalogenElement, registeredElement } from '@halogenhq/core/registry';
    import type { Snippet } from 'svelte';
    import UnknownComponent from '@/components/unknown-component.svelte';
    import { useFormContext } from '@/lib/use-form-context';

    // The element waits for its module to define it, with `fallback` in its place, and renders as it would anywhere
    // else: its props are its properties before it connects, with a field's `id` as `controlId`, a page's `title` as
    // `pageTitle` and a field's `ariaDescribedBy` as `describedBy`, since the element has properties of the first two
    // names already and the last reads as a misspelt ARIA attribute. A field's `onChange` takes `halogen-change`, its
    // `onBlur` the native `focusout`, and a page element's `halogen-layout` goes to `onLayout`, which passes it to the
    // panel's layout. A layout element's children render in its light DOM, each under its slot.
    let {
        name,
        props,
        onLayout,
        children,
        fallback,
    }: {
        // The name that the host's asset module registers the element under.
        name: string;
        // As a renderer's component of its kind gets them.
        props: object;
        onLayout?: (detail: HalogenLayoutDetail) => void;
        children?: Snippet;
        fallback?: Snippet;
    } = $props();

    const form = useFormContext();

    // An element that the platform has already renders without waiting.
    const tag = $derived.by(() => {
        const element = registeredElement(name);
        if (element && customElements.get(element.tag)) return takingProps(element.tag);
        return defineHalogenElement(name).then((defined) => defined && takingProps(defined));
    });

    const boundOf = (tag: string) => {
        const { id, title, ariaDescribedBy, onChange, onBlur, ...all } = props as Record<string, unknown>;
        if (id !== undefined) all.controlId = id;
        if (ariaDescribedBy !== undefined) all.describedBy = ariaDescribedBy;
        if (title !== undefined) all.pageTitle = title;
        if (form && takesForm(tag)) all.form = form;
        const attributes: Record<string, unknown> = { [PROPS]: all };
        if (typeof onChange === 'function') {
            attributes[`on${HALOGEN_CHANGE}`] = (event: CustomEvent) => onChange(event.detail);
        }
        if (typeof onBlur === 'function') attributes.onfocusout = () => onBlur();
        if (onLayout) {
            attributes[`on${HALOGEN_LAYOUT}`] = (event: CustomEvent<HalogenLayoutDetail>) => onLayout(event.detail);
        }
        return attributes;
    };
</script>

{#await tag}
    {@render fallback?.()}
{:then defined}
    {#if defined}
        <svelte:element this={defined} {...boundOf(defined)}>{@render children?.()}</svelte:element>
    {:else}
        <UnknownComponent {name} isBroken={registeredElement(name) !== undefined} />
    {/if}
{/await}
