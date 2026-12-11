import type { CustomFieldProps } from '@halogenhq/core';
import { Button, InputGroup, InputGroupAddon, InputGroupInput, InputGroupText } from '@halogenhq/react';
import { circleMarker, map as leafletMap, tileLayer, type CircleMarker, type Map as LeafletMap } from 'leaflet';
import { useEffect, useRef } from 'react';
import type { MapPickerProps } from '../map-picker.schema';

/** A point on the map, as the venue's `location` column holds it. */
type Point = { lat: number | null; lng: number | null };

/** OpenStreetMap's tiles, which the panel's CSP lets the page load (`src/admin/mod.rs`), with the credit they ask for. */
const TILES = 'https://tile.openstreetmap.org/{z}/{x}/{y}.png';
const CREDIT = '&copy; <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a> contributors';

/** Six decimals place a point to about ten centimetres, closer than an organiser can click. */
const round = (degrees: number) => Math.round(degrees * 1e6) / 1e6;

/**
 * The control of a venue's location: a map of OpenStreetMap's tiles, drawn by Leaflet, on which a click places the
 * venue, and its latitude and longitude, which an organiser can also type, written as `{ lat, lng }`. The map starts at
 * the venue, or at the center that the server's `MapPickerProps` give, at their zoom, and a button goes back to that
 * center. The map's own container stacks its panes, so that they never rise over the form's sticky action bar, and it
 * is measured again whenever its region's width changes, as in a form that moves its aside.
 */
export default function MapPicker({
    component,
    value,
    onChange,
    onBlur,
    id,
    ariaDescribedBy,
    error,
    disabled,
}: CustomFieldProps<MapPickerProps>) {
    const { center, zoom } = component.props;
    const point = value && typeof value === 'object' && !Array.isArray(value) ? (value as Point) : null;
    const placed = point?.lat != null && point.lng != null ? ([point.lat, point.lng] as [number, number]) : null;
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

    const write = (key: keyof Point, text: string) =>
        onChange({ lat: point?.lat ?? null, lng: point?.lng ?? null, [key]: text === '' ? null : Number(text) });
    const coordinate = (key: keyof Point, short: string, label: string, controlId: string) => (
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
                aria-invalid={!!error}
                value={point?.[key]?.toString() ?? ''}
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
                aria-label="Map: click to place the venue"
                className="isolate h-64 overflow-hidden rounded-lg border @xl:h-80"
            />
            <div className="grid gap-3 @md:grid-cols-2">
                {coordinate('lat', 'Lat', 'Latitude', id)}
                {coordinate('lng', 'Lng', 'Longitude', `${id}-lng`)}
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
                    Use the center
                </Button>
            </div>
        </div>
    );
}
