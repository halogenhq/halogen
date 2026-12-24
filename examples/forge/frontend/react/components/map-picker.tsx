import type { CustomFieldProps } from '@halogenhq/core';
import { Button, InputGroup, InputGroupAddon, InputGroupInput, InputGroupText } from '@halogenhq/react';
import { circleMarker, map as leafletMap, tileLayer, type CircleMarker, type Map as LeafletMap } from 'leaflet';
import { useEffect, useRef, useState } from 'react';
import type { Location, MapPickerProps } from '../../../schemas/map-picker.schema';

// Text that may read as no number yet.
type Coordinates = Record<keyof Location, string>;

// The panel's CSP lets the page load the tiles (`src/admin/mod.rs`).
const TILES = 'https://tile.openstreetmap.org/{z}/{x}/{y}.png';
const CREDIT = '&copy; <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a> contributors';

// Six decimals place a point to about ten centimeters, closer than an organizer can click.
const round = (degrees: number) => Math.round(degrees * 1e6) / 1e6;

function degrees(text: string): number | null {
    const number = text.trim() === '' ? Number.NaN : Number(text);
    return Number.isFinite(number) ? number : null;
}

const coordinates = (location: Location | null): Coordinates => ({
    lat: location?.lat.toString() ?? '',
    lng: location?.lng.toString() ?? '',
});

export default function MapPicker({
    component,
    value,
    onChange,
    onBlur,
    id,
    ariaDescribedBy,
    error,
    disabled,
}: CustomFieldProps<MapPickerProps, Location>) {
    const { center, zoom, map: mapLabel, latitude, lat, longitude, lng, useCenter } = component.props;
    // A list's filter reads its value from the query string, as text.
    const placed = value ? ([Number(value.lat), Number(value.lng)] as [number, number]) : null;
    const [text, setText] = useState(() => coordinates(value));
    const element = useRef<HTMLDivElement>(null);
    const view = useRef<{ map: LeafletMap; marker: CircleMarker } | null>(null);
    const change = useRef(onChange);
    change.current = onChange;

    useEffect(() => {
        const container = element.current;
        if (!container) return;
        const map = leafletMap(container, { center: placed ?? center, zoom, zoomControl: false });
        tileLayer(TILES, { attribution: CREDIT, maxZoom: 19 }).addTo(map);
        const marker = circleMarker(placed ?? center, {
            radius: 8,
            className: 'fill-primary stroke-primary-foreground',
            fillOpacity: 1,
            weight: 2,
        });
        if (placed) marker.addTo(map);
        map.on('click', (event) => change.current({ lat: round(event.latlng.lat), lng: round(event.latlng.lng) }));
        const resize = new ResizeObserver(() => map.invalidateSize());
        resize.observe(container);
        view.current = { map, marker };
        return () => {
            resize.disconnect();
            map.remove();
            view.current = null;
        };
        // The map is made once, where the value first places it; the effect below follows the value.
    }, []);

    useEffect(() => {
        const current = view.current;
        if (!current) return;
        if (!placed) {
            current.marker.remove();
            return;
        }
        current.marker.setLatLng(placed).addTo(current.map);
        if (!current.map.getBounds().contains(placed)) current.map.panTo(placed);
    }, [placed?.[0], placed?.[1]]);

    useEffect(() => {
        const map = view.current?.map;
        if (!map) return;
        for (const handler of [map.dragging, map.scrollWheelZoom, map.doubleClickZoom, map.keyboard, map.touchZoom]) {
            if (disabled) handler.disable();
            else handler.enable();
        }
    }, [disabled]);

    // A value from elsewhere, a click on the map or "Locate on map", replaces the inputs' text, which a value that the
    // text itself wrote leaves as typed, so that "21." keeps its point.
    useEffect(() => {
        setText((current) =>
            degrees(current.lat) === (value?.lat ?? null) && degrees(current.lng) === (value?.lng ?? null)
                ? current
                : coordinates(value),
        );
    }, [value?.lat, value?.lng]);

    const empty = text.lat.trim() === '' && text.lng.trim() === '';
    const write = (key: keyof Location, entered: string) => {
        const next = { ...text, [key]: entered };
        setText(next);
        const [lat, lng] = [degrees(next.lat), degrees(next.lng)];
        if (lat !== null && lng !== null) onChange({ lat, lng });
        else if (next.lat.trim() === '' && next.lng.trim() === '') onChange(null);
    };
    const coordinate = (key: keyof Location, short: string, label: string, controlId: string) => (
        <InputGroup>
            <InputGroupAddon>
                <InputGroupText>{short}</InputGroupText>
            </InputGroupAddon>
            <InputGroupInput
                id={controlId}
                type="number"
                step="any"
                aria-label={label}
                aria-describedby={ariaDescribedBy}
                aria-invalid={!!error || (!empty && degrees(text[key]) === null)}
                value={text[key]}
                disabled={disabled}
                onBlur={onBlur}
                onChange={(event) => write(key, event.target.value)}
            />
        </InputGroup>
    );

    return (
        <div className="@container flex flex-col gap-3" data-map-picker="">
            <div
                ref={element}
                role="region"
                aria-label={mapLabel}
                // `isolate` keeps the map's panes under the form's sticky action bar.
                className="isolate h-64 overflow-hidden rounded-lg border @xl:h-80"
            />
            <div className="grid gap-3 @md:grid-cols-2">
                {coordinate('lat', lat, latitude, id)}
                {coordinate('lng', lng, longitude, `${id}-lng`)}
                <Button
                    type="button"
                    variant="outline"
                    className="relative justify-self-start hit-area"
                    disabled={disabled}
                    onClick={() => {
                        onChange({ lat: center[0], lng: center[1] });
                        view.current?.map.setView(center, zoom);
                    }}
                >
                    {useCenter}
                </Button>
            </div>
        </div>
    );
}
