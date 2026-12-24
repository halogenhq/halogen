<script setup lang="ts">
import type { CustomFieldProps } from '@halogenhq/core';
import { Button, InputGroup, InputGroupAddon, InputGroupInput, InputGroupText } from '@halogenhq/vue';
import { circleMarker, map as leafletMap, tileLayer, type CircleMarker, type Map as LeafletMap } from 'leaflet';
import { computed, onBeforeUnmount, onMounted, ref, useTemplateRef, watch } from 'vue';
import type { Location, MapPickerProps } from '../../../schemas/map-picker.schema';

const { component, value, onChange, id, disabled } = defineProps<CustomFieldProps<MapPickerProps, Location>>();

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
const text = ref(coordinates(value));
const isEmpty = computed(() => text.value.lat.trim() === '' && text.value.lng.trim() === '');
const inputs = computed(() => {
    const { lat, latitude, lng, longitude } = component.props;
    return [
        { key: 'lat', short: lat, label: latitude, id },
        { key: 'lng', short: lng, label: longitude, id: `${id}-lng` },
    ] as const;
});

function write(key: keyof Location, entered: string) {
    text.value = { ...text.value, [key]: entered };
    const [lat, lng] = [degrees(text.value.lat), degrees(text.value.lng)];
    if (lat !== null && lng !== null) onChange({ lat, lng });
    else if (isEmpty.value) onChange(null);
}

// A value from elsewhere, a click on the map or "Locate on map", replaces the inputs' text, which a value that the text
// itself wrote leaves as typed, so that "21." keeps its point.
watch(
    () => [value?.lat ?? null, value?.lng ?? null],
    ([lat, lng]) => {
        if (degrees(text.value.lat) !== lat || degrees(text.value.lng) !== lng) text.value = coordinates(value);
    },
);

// A list's filter reads its value from the query string, as text.
const placed = () => (value ? ([Number(value.lat), Number(value.lng)] as [number, number]) : null);
const container = useTemplateRef('map-element');
let map: LeafletMap | undefined;
let marker: CircleMarker | undefined;
let resize: ResizeObserver | undefined;

function place() {
    const at = placed();
    if (!map || !marker) return;
    if (!at) {
        marker.remove();
        return;
    }
    marker.setLatLng(at).addTo(map);
    if (!map.getBounds().contains(at)) map.panTo(at);
}

function follow(isDisabled: boolean) {
    if (!map) return;
    for (const handler of [map.dragging, map.scrollWheelZoom, map.doubleClickZoom, map.keyboard, map.touchZoom]) {
        if (isDisabled) handler.disable();
        else handler.enable();
    }
}

onMounted(() => {
    const { center, zoom } = component.props;
    const at = placed() ?? center;
    map = leafletMap(container.value!, { center: at, zoom, zoomControl: false });
    tileLayer(TILES, { attribution: CREDIT, maxZoom: 19 }).addTo(map);
    marker = circleMarker(at, {
        radius: 8,
        className: 'fill-primary stroke-primary-foreground',
        fillOpacity: 1,
        weight: 2,
    });
    map.on('click', (event) => onChange({ lat: round(event.latlng.lat), lng: round(event.latlng.lng) }));
    resize = new ResizeObserver(() => map?.invalidateSize());
    resize.observe(container.value!);
    place();
    follow(disabled);
});
onBeforeUnmount(() => {
    resize?.disconnect();
    map?.remove();
});
watch(() => placed()?.join(), place);
watch(() => disabled, follow);

function useCenter() {
    const { center, zoom } = component.props;
    onChange({ lat: center[0], lng: center[1] });
    map?.setView(center, zoom);
}
</script>

<template>
    <div class="@container flex flex-col gap-3" data-map-picker="">
        <!-- `isolate` keeps the map's panes under the form's sticky action bar. -->
        <div
            ref="map-element"
            role="region"
            :aria-label="component.props.map"
            class="isolate h-64 overflow-hidden rounded-lg border @xl:h-80"
        />
        <div class="grid gap-3 @md:grid-cols-2">
            <InputGroup v-for="input in inputs" :key="input.key">
                <InputGroupAddon>
                    <InputGroupText>{{ input.short }}</InputGroupText>
                </InputGroupAddon>
                <InputGroupInput
                    :id="input.id"
                    type="number"
                    step="any"
                    :aria-label="input.label"
                    :aria-describedby="ariaDescribedBy"
                    :aria-invalid="!!error || (!isEmpty && degrees(text[input.key]) === null)"
                    :model-value="text[input.key]"
                    :disabled="disabled"
                    @blur="onBlur?.()"
                    @update:model-value="write(input.key, $event)"
                />
            </InputGroup>
            <Button
                type="button"
                variant="outline"
                class="relative justify-self-start hit-area"
                :disabled="disabled"
                @click="useCenter"
            >
                {{ component.props.useCenter }}
            </Button>
        </div>
    </div>
</template>
