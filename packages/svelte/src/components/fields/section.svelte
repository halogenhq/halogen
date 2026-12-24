<script module lang="ts">
    import { slug } from '@halogenhq/core';

    // The anchor of a section, which the form's table of contents links to.
    export function sectionId(heading: string) {
        return `section-${slug(heading)}`;
    }
</script>

<script lang="ts">
    import { readJson, writeJson, type EntryAction, type FormAction, type Section } from '@halogenhq/core';
    import { untrack, type Snippet } from 'svelte';
    import { ActionsRow } from '@/components/fields/form-actions';
    import Icon from '@/components/icon.svelte';
    import { Button } from '@/components/patterns/button';
    import { Section as SectionPattern } from '@/components/patterns/section';
    import StatusBadge from '@/components/patterns/status-badge.svelte';
    import { useTranslator } from '@/lib/i18n';
    import { openOnInvalid } from '@/lib/open-on-invalid';
    import { useBrowserState } from '@/lib/use-hydrated.svelte';
    import { useRememberedKey } from '@/lib/use-query-key.svelte';

    // A schema's section as the section pattern draws it. It opens as the user last left it when it keeps its state, and
    // expands when one of its fields has an error or fails the browser's validation.
    let {
        component,
        invalid,
        nested = false,
        count,
        onSave,
        saving = false,
        recordAction,
        children,
    }: {
        component: Section;
        // Whether one of the section's fields has an error, which expands a collapsed section.
        invalid: boolean;
        // Whether the section is inside another card, which then draws it flat, its title one level down.
        nested?: boolean;
        // Of what the section lists, beside its heading.
        count?: number;
        // Saves its fields alone, which its `saveSection` footer action does on an edit page.
        onSave?: () => void;
        // Whether a save runs, which disables the section's own.
        saving?: boolean;
        // A record action of an infolist section's header on the record, which only a record's View page runs.
        recordAction?: Snippet<[EntryAction]>;
        children: Snippet;
    } = $props();
    const t = useTranslator();

    const remembered = untrack(() =>
        useRememberedKey(component.persistCollapsed ? `section:${sectionId(component.heading)}` : null),
    );
    const open = useBrowserState(
        () => !component.collapsed || invalid,
        () => {
            const stored = remembered.current && readJson(remembered.current, 'text');
            return (stored ? stored === 'open' : !component.collapsed) || invalid;
        },
    );
    $effect.pre(() => {
        if (invalid) untrack(() => (open.current = true));
    });

    function toggle(next: boolean) {
        open.current = next;
        if (remembered.current) writeJson(remembered.current, next ? 'open' : 'collapsed', 'text');
    }

    const reveal = openOnInvalid(() => {
        if (!component.collapsible || open.current) return false;
        return (open.current = true);
    });

    const footerActions = $derived(
        (component.footerActions ?? []).filter((action): action is FormAction => action !== 'saveSection'),
    );
    const isSaved = $derived(!!onSave && !!component.footerActions?.includes('saveSection'));
    const formActions = $derived(
        (component.headerActions ?? []).filter((action): action is FormAction => !('action' in action)),
    );
    const recordActions = $derived(
        recordAction
            ? (component.headerActions ?? []).filter((action): action is EntryAction => 'action' in action)
            : [],
    );
</script>

{#snippet title()}
    {component.heading}{#if count !== undefined}{' '}<StatusBadge>{count}</StatusBadge>{/if}
{/snippet}

{#snippet icon()}
    {#if component.icon}<Icon name={component.icon} aria-hidden="true" class="size-4 shrink-0" />{/if}
{/snippet}

{#snippet actions()}
    {#if formActions.length > 0}<ActionsRow actions={formActions} />{/if}
    {#each recordActions as action (action.action.name)}{@render recordAction?.(action)}{/each}
{/snippet}

{#snippet footer()}
    {#if isSaved}
        <Button type="button" variant="outline" disabled={saving} onclick={onSave}>
            {t('forms.layouts.section.save')}
        </Button>
    {/if}
    <ActionsRow actions={footerActions} />
{/snippet}

<SectionPattern
    {@attach reveal}
    id={sectionId(component.heading)}
    {title}
    icon={component.icon ? icon : undefined}
    headingLevel={nested ? 3 : 2}
    description={component.description ?? undefined}
    actions={formActions.length > 0 || recordActions.length > 0 ? actions : undefined}
    footer={isSaved || footerActions.length > 0 ? footer : undefined}
    variant={nested ? 'flat' : component.compact ? 'compact' : 'card'}
    secondary={component.secondary}
    aside={component.aside}
    collapsible={component.collapsible}
    bind:open={() => open.current, (next) => toggle(next === true)}
    {children}
/>
