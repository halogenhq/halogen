<script module lang="ts">
    import type { ContainerSize } from '@halogenhq/core';

    // Whole class names, so that Tailwind finds them: the form's container is as wide as the row of its sections.
    const hidden: Record<ContainerSize | 'default', string> = {
        default: 'hidden',
        xs: '@xs/form:hidden',
        sm: '@sm/form:hidden',
        md: '@md/form:hidden',
        lg: '@lg/form:hidden',
        xl: '@xl/form:hidden',
        '2xl': '@2xl/form:hidden',
        '3xl': '@3xl/form:hidden',
        '4xl': '@4xl/form:hidden',
        '5xl': '@5xl/form:hidden',
        '6xl': '@6xl/form:hidden',
        '7xl': '@7xl/form:hidden',
    };
</script>

<script lang="ts">
    import { sectionId } from '@/components/fields/section.svelte';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { useSectionInView } from '@/lib/use-section-in-view.svelte';
    import { useShown } from '@/lib/use-shown.svelte';

    // A page of settings draws it as a `line`, as tabs are; a form's own can follow a record's tabs, so it is quieter.
    // 2.75rem high, which the page's sticky offset adds while the table of contents shows, so that the next sticky layer
    // sticks under it and the focus scrolls clear of it. It hides from `hiddenFrom`, where the form's sections sit side
    // by side, and then leaves the offset alone.
    let {
        headings,
        hiddenFrom,
        isLine = false,
    }: { headings: string[]; hiddenFrom?: ContainerSize | 'default'; isLine?: boolean } = $props();
    const t = useTranslator();
    let nav = $state<HTMLElement>();
    const shown = useShown(() => nav);
    // Sections of one heading share its link.
    const links = $derived([...new Set(headings)].map((heading) => ({ heading, id: sectionId(heading) })));
    const inView = useSectionInView(() => links.map(({ id }) => id));
</script>

{#if headings.length > 0}
    <nav
        bind:this={nav}
        aria-label={t('forms.table_of_contents')}
        data-section-links={shown.current ? '' : undefined}
        class={cn(
            'sticky top-(--header-height) z-20 -mx-1 flex h-11 items-stretch bg-background text-sm',
            hiddenFrom && hidden[hiddenFrom],
        )}
    >
        <ul
            class={cn(
                'flex min-w-0 overflow-x-auto supports-[animation-timeline:scroll()]:scroll-fade-x',
                isLine ? 'mx-1 w-full gap-x-6 shadow-[inset_0_-1px_var(--border)]' : 'items-center gap-x-1 px-1',
            )}
        >
            {#each links as { heading, id } (heading)}
                <li class="flex shrink-0">
                    <a
                        href={`#${id}`}
                        aria-current={id === inView.current ? 'location' : undefined}
                        class={cn(
                            'inline-flex items-center font-medium text-muted-foreground outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring aria-[current=location]:text-foreground',
                            isLine
                                ? 'border-y-2 border-transparent focus-visible:ring-inset aria-[current=location]:border-b-foreground'
                                : 'relative h-8 rounded-lg px-2.5 hit-area aria-[current=location]:bg-secondary',
                        )}
                        onclick={() => inView.follow(id)}
                    >
                        {heading}
                    </a>
                </li>
            {/each}
        </ul>
    </nav>
{/if}
