import { createElement as h } from 'react';

/** The map at `point`, `{ lat, lng }`, at `zoom`, or nothing for a value that isn't a point. */
function mapUrl(point, zoom) {
    if (!point || typeof point !== 'object' || typeof point.lat !== 'number' || typeof point.lng !== 'number') {
        return null;
    }
    return `https://www.openstreetmap.org/?mlat=${point.lat}&mlon=${point.lng}#map=${zoom}/${point.lat}/${point.lng}`;
}

/**
 * A venue's coordinates in the table, as a link to the map.
 *
 * @param {import('@halogenhq/react').CustomColumnProps<import('../../../resources/js/halogen/location.gen').LocationProps>} props
 */
export function LocationColumn({ column, value }) {
    const url = mapUrl(value, column.props.zoom);
    if (!url) {
        return h('span', { className: 'text-muted-foreground' }, '—');
    }
    return h(
        'a',
        { href: url, target: '_blank', rel: 'noreferrer', className: 'underline underline-offset-4' },
        `${value.lat.toFixed(4)}, ${value.lng.toFixed(4)}`,
    );
}

/**
 * A venue's place on its View page, as its coordinates and a link to the map.
 *
 * @param {import('@halogenhq/react').CustomEntryProps<import('../../../resources/js/halogen/location.gen').LocationProps>} props
 */
export function LocationEntry({ component, value }) {
    const url = mapUrl(value, component.props.zoom);
    if (!url) {
        return h('span', { className: 'text-muted-foreground' }, 'No location');
    }
    return h(
        'a',
        { href: url, target: '_blank', rel: 'noreferrer', className: 'underline underline-offset-4' },
        `Open the map at ${value.lat.toFixed(4)}, ${value.lng.toFixed(4)}`,
    );
}
