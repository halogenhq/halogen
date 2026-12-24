import type { CustomColumnProps, CustomEntryProps } from '@halogenhq/core';
import type { ReactNode } from 'react';
import type { Location, LocationProps } from '../../../schemas/location.schema';

/** A venue's coordinates in the table, as a link to the map. */
export function LocationColumn({ column, value }: CustomColumnProps<LocationProps, Location>) {
    if (!value) return <span className="text-muted-foreground">—</span>;
    return (
        <MapLink location={value} zoom={column.props.zoom}>
            {value.lat.toFixed(4)}, {value.lng.toFixed(4)}
        </MapLink>
    );
}

/** A venue's place on its View page, as its coordinates and a link to the map. */
export function LocationEntry({ component, value }: CustomEntryProps<LocationProps, Location>) {
    const { zoom, openMap, noLocation } = component.props;
    return <PlaceLink location={value} zoom={zoom} openMap={openMap} noLocation={noLocation} />;
}

/**
 * The link to the map at `location`, at `zoom`, or `noLocation` when there is none, in the reader's words: `openMap`
 * names the link, with its `:place`.
 */
export function PlaceLink({
    location,
    zoom,
    openMap,
    noLocation,
}: {
    location: Location | null;
    zoom: number;
    openMap: string;
    noLocation?: string;
}) {
    if (!location) return <span className="text-muted-foreground">{noLocation}</span>;
    const place = `${location.lat.toFixed(4)}, ${location.lng.toFixed(4)}`;
    return (
        <MapLink location={location} zoom={zoom}>
            {openMap.replace(':place', place)}
        </MapLink>
    );
}

/** A link to the map at `location`, at `zoom`, in a new tab. */
function MapLink({
    location: { lat, lng },
    zoom,
    children,
}: {
    location: Location;
    zoom: number;
    children: ReactNode;
}) {
    return (
        <a
            href={`https://www.openstreetmap.org/?mlat=${lat}&mlon=${lng}#map=${zoom}/${lat}/${lng}`}
            target="_blank"
            rel="noreferrer"
            className="relative hit-area underline underline-offset-4"
        >
            {children}
        </a>
    );
}
