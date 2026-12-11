import type { CustomColumnProps, CustomEntryProps } from '@halogenhq/core';
import type { ReactNode } from 'react';
import type { LocationProps } from '../location.schema';

/** A point on the map, as the venue's `location` column holds it. */
type Point = { lat: number; lng: number };

/** The point that `value` holds, or nothing for a value that isn't one. */
function pointOf(value: unknown): Point | null {
    if (!value || typeof value !== 'object') return null;
    const { lat, lng } = value as Partial<Point>;
    return typeof lat === 'number' && typeof lng === 'number' ? { lat, lng } : null;
}

/** A venue's coordinates in the table, as a link to the map. */
export function LocationColumn({ column, value }: CustomColumnProps<LocationProps>) {
    const point = pointOf(value);
    if (!point) return <span className="text-muted-foreground">—</span>;
    return (
        <MapLink point={point} zoom={column.props.zoom}>
            {point.lat.toFixed(4)}, {point.lng.toFixed(4)}
        </MapLink>
    );
}

/** A venue's place on its View page, as its coordinates and a link to the map. */
export function LocationEntry({ component, value }: CustomEntryProps<LocationProps>) {
    return <PlaceLink value={value} zoom={component.props.zoom} />;
}

/** The link to the map at the place that `value` holds, at `zoom`, or a note that it has none. */
export function PlaceLink({ value, zoom }: { value: unknown; zoom: number }) {
    const point = pointOf(value);
    if (!point) return <span className="text-muted-foreground">No location</span>;
    return (
        <MapLink point={point} zoom={zoom}>
            Open the map at {point.lat.toFixed(4)}, {point.lng.toFixed(4)}
        </MapLink>
    );
}

/** A link to the map at `point`, at `zoom`, in a new tab. */
function MapLink({ point: { lat, lng }, zoom, children }: { point: Point; zoom: number; children: ReactNode }) {
    return (
        <a
            href={`https://www.openstreetmap.org/?mlat=${lat}&mlon=${lng}#map=${zoom}/${lat}/${lng}`}
            target="_blank"
            rel="noreferrer"
            className="underline underline-offset-4"
        >
            {children}
        </a>
    );
}
