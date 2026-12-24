<script lang="ts">
    import type { CustomFieldProps } from '@halogenhq/core';
    import { Button, InputGroup, InputGroupAddon, InputGroupInput, InputGroupText } from '@halogenhq/svelte';
    import { circleMarker, map as leafletMap, tileLayer, type CircleMarker, type Map as LeafletMap } from 'leaflet';
    import { onMount, untrack } from 'svelte';
    import type { Location, MapPickerProps } from '../../js/halogen/map-picker.schema';

    let {
        component,
        value,
        onChange,
        onBlur,
        id,
        ariaDescribedBy,
        error,
        disabled,
    }: CustomFieldProps<MapPickerProps, Location> = $props();

    // The panel's CSP lets the page load the tiles (`src/admin/mod.rs`).
    const TILES = 'https://tile.openstreetmap.org/{z}/{x}/{y}.png';
    const CREDIT = '&copy; <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a> contributors';

    // Six decimals place a point to about ten centimeters, closer than an organizer can click.
    const round = (degrees: number) => Math.round(degrees * 1e6) / 1e6;

    function degrees(text: string): number | null {
        const number = text.trim() === '' ? Number.NaN : Number(text);
        return Number.isFinite(number) ? number : null;
    }

    const coordinates = (location: Location | null) => ({
        lat: location?.lat.toString() ?? '',
        lng: location?.lng.toString() ?? '',
    });

    // Text that may read as no number yet.
    let text = $state.raw(untrack(() => coordinates(value)));
    const isEmpty = $derived(text.lat.trim() === '' && text.lng.trim() === '');
    const inputs = $derived([
        { key: 'lat', short: component.props.lat, label: component.props.latitude, id },
        { key: 'lng', short: component.props.lng, label: component.props.longitude, id: `${id}-lng` },
    ] as const);

    function write(key: keyof Location, entered: string) {
        text = { ...text, [key]: entered };
        const [lat, lng] = [degrees(text.lat), degrees(text.lng)];
        if (lat !== null && lng !== null) onChange({ lat, lng });
        else if (isEmpty) onChange(null);
    }

    const lat = $derived(value?.lat ?? null);
    const lng = $derived(value?.lng ?? null);

    // A value from elsewhere, a click on the map or "Locate on map", replaces the inputs' text, which a value that the
    // text itself wrote leaves as typed, so that "21." keeps its point.
    $effect(() => {
        const next = { lat, lng };
        untrack(() => {
            if (degrees(text.lat) !== next.lat || degrees(text.lng) !== next.lng) text = coordinates(value);
        });
    });

    // A list's filter reads its value from the query string, as text.
    const placed = $derived<[number, number] | null>(
        lat === null || lng === null ? null : [Number(lat), Number(lng)],
    );
    let container: HTMLDivElement;
    let view = $state.raw<{ map: LeafletMap; marker: CircleMarker }>();

    onMount(() => {
        const { center, zoom } = component.props;
        const map = leafletMap(container, { center: placed ?? center, zoom, zoomControl: false });
        tileLayer(TILES, { attribution: CREDIT, maxZoom: 19 }).addTo(map);
        const marker = circleMarker(placed ?? center, {
            radius: 8,
            className: 'fill-primary stroke-primary-foreground',
            fillOpacity: 1,
            weight: 2,
        });
        map.on('click', (event) => onChange({ lat: round(event.latlng.lat), lng: round(event.latlng.lng) }));
        const resize = new ResizeObserver(() => map.invalidateSize());
        resize.observe(container);
        view = { map, marker };
        return () => {
            resize.disconnect();
            map.remove();
        };
    });

    $effect(() => {
        if (!view) return;
        if (!placed) {
            view.marker.remove();
            return;
        }
        view.marker.setLatLng(placed).addTo(view.map);
        if (!view.map.getBounds().contains(placed)) view.map.panTo(placed);
    });

    $effect(() => {
        if (!view) return;
        const { dragging, scrollWheelZoom, doubleClickZoom, keyboard, touchZoom } = view.map;
        for (const handler of [dragging, scrollWheelZoom, doubleClickZoom, keyboard, touchZoom]) {
            if (disabled) handler.disable();
            else handler.enable();
        }
    });

    function useCenter() {
        const { center, zoom } = component.props;
        onChange({ lat: center[0], lng: center[1] });
        view?.map.setView(center, zoom);
    }
</script>

<div class="@container flex flex-col gap-3" data-map-picker="">
    <!-- `isolate` keeps the map's panes under the form's sticky action bar. -->
    <div
        bind:this={container}
        role="region"
        aria-label={component.props.map}
        class="isolate h-64 overflow-hidden rounded-lg border @xl:h-80"
    ></div>
    <div class="grid gap-3 @md:grid-cols-2">
        {#each inputs as input (input.key)}
            <InputGroup>
                <InputGroupAddon>
                    <InputGroupText>{input.short}</InputGroupText>
                </InputGroupAddon>
                <InputGroupInput
                    id={input.id}
                    type="number"
                    step="any"
                    aria-label={input.label}
                    aria-describedby={ariaDescribedBy}
                    aria-invalid={!!error || (!isEmpty && degrees(text[input.key]) === null)}
                    bind:value={() => text[input.key], (entered) => write(input.key, entered ?? '')}
                    {disabled}
                    onblur={() => onBlur?.()}
                />
            </InputGroup>
        {/each}
        <Button
            type="button"
            variant="outline"
            class="relative justify-self-start hit-area"
            {disabled}
            onclick={useCenter}
        >
            {component.props.useCenter}
        </Button>
    </div>
</div>
