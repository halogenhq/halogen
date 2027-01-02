<script module lang="ts">
    const NONE = '—';
</script>

<script lang="ts">
    import { phoneCountries } from '@halogenhq/core/phone';
    import { ComboboxEmpty } from '@/components/patterns/combobox-empty';
    import PopupSearch from '@/components/patterns/popup-search.svelte';
    import {
        Combobox,
        ComboboxContent,
        ComboboxItem,
        ComboboxList,
        ComboboxTrigger,
        useComboboxAnchor,
    } from '@/components/ui/combobox';
    import { InputGroupButton, InputGroupText } from '@/components/ui/input-group';
    import { useLanguage, useTranslator } from '@/lib/i18n';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';
    import { useListAnnouncement } from '@/lib/use-list-announcement.svelte';

    let {
        countries,
        country,
        withCallingCode,
        locked,
        anchor,
        onChange,
    }: {
        countries: string[] | undefined;
        country: string | null;
        withCallingCode: boolean;
        locked: boolean;
        // The popup opens under the whole field.
        anchor: HTMLElement | null;
        onChange: (country: string) => void;
    } = $props();
    const t = useTranslator();
    const language = useLanguage();
    const announcement = useListAnnouncement();
    const sheet = useIsBelow(() => 'sm');
    const button = useComboboxAnchor();
    // The search is the popup's, so it starts empty at each opening, and the focus goes back to the button.
    let query = $state('');

    const offered = $derived(phoneCountries(countries, language.current));
    const byCode = $derived(new Map(offered.map((each) => [each.code, each])));
    const items = $derived(
        offered.map(({ code, name, callingCode }) => ({
            value: code,
            label: name,
            keywords: [code, callingCode, callingCode.slice(1)],
        })),
    );
    // A pasted number may be of a country that the input doesn't offer, which the server then refuses.
    const chosen = $derived(
        country === null ? undefined : (byCode.get(country) ?? phoneCountries([country], language.current)[0]),
    );
    // The name holds the text that the button shows, which a voice control user says.
    const label = $derived(
        chosen
            ? t('forms.fields.phone.country', { country: chosen.name, code: `${chosen.code} ${chosen.callingCode}` })
            : t('forms.fields.phone.pick'),
    );
</script>

{#snippet shown()}
    <span>{chosen?.code ?? NONE}</span>
    {' '}
    {#if withCallingCode && chosen}<span class="text-muted-foreground">{chosen.callingCode}</span>{/if}
{/snippet}

{#if locked || (offered.length === 1 && offered[0].code === country)}
    <InputGroupText class="gap-1 ps-0.5 tabular-nums">
        <span class="sr-only">{chosen ? label : ''}</span>
        <span aria-hidden="true" class="contents">{@render shown()}</span>
    </InputGroupText>
{:else}
    <Combobox
        bind:query
        {items}
        bind:value={() => country, (next) => next && next !== country && onChange(next)}
        {announcement}
        presentation={sheet.current ? 'sheet' : 'popover'}
        onOpenChange={(open) => open && (query = '')}
        onOpenChangeComplete={(open) => open || button.current?.focus()}
    >
        <ComboboxTrigger {...button.props} aria-label={label}>
            {#snippet render({ props, children, state })}
                <InputGroupButton {...props} class="relative hit-area text-foreground tabular-nums">
                    {@render children?.(state)}
                </InputGroupButton>
            {/snippet}
            {@render shown()}
        </ComboboxTrigger>
        <ComboboxContent
            {anchor}
            class="responsive-dialog min-w-64! data-[presentation=sheet]:h-dvh data-[presentation=popover]:max-h-[max(var(--available-height),12rem)]"
            aria-label={t('forms.fields.phone.pick')}
        >
            <PopupSearch
                autofocus={!sheet.current}
                label={t('forms.fields.phone.search')}
                placeholder={t('forms.fields.phone.search')}
            />
            <ComboboxEmpty>{t('forms.fields.phone.empty')}</ComboboxEmpty>
            <ComboboxList class="group-data-[presentation=sheet]/combobox-content:max-h-none">
                {#snippet children(state)}
                    <!-- Those that the search finds. -->
                    {#each state.items as { value: string }[] as { value } (value)}
                        {const each = $derived(byCode.get(value))}
                        {#if each}
                            <ComboboxItem value={each.code} label={each.name}>
                                <span class="truncate">{each.name}</span>
                                <span dir="ltr" class="ms-auto text-muted-foreground tabular-nums">
                                    {each.callingCode}
                                </span>
                            </ComboboxItem>
                        {/if}
                    {/each}
                {/snippet}
            </ComboboxList>
        </ComboboxContent>
    </Combobox>
{/if}
