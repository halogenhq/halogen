import type { CustomFieldProps } from '@halogenhq/core';
import { Button, Input } from '@halogenhq/react';
import type { MapPickerProps } from '../map-picker.gen';

/** A point on the map, as the venue's `location` column holds it. */
type Point = { lat: number | null; lng: number | null };

/**
 * The control of a venue's location: its latitude and longitude, which it writes as `{ lat, lng }`, and a button that
 * goes back to the center that the server's `MapPickerProps` give, at their zoom.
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
    const write = (key: keyof Point, text: string) =>
        onChange({ lat: point?.lat ?? null, lng: point?.lng ?? null, [key]: text === '' ? null : Number(text) });
    const coordinate = (key: keyof Point, label: string, controlId: string) => (
        <Input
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
    );

    return (
        <div className="flex flex-col gap-2" data-map-picker="">
            <div className="grid grid-cols-2 gap-2">
                {coordinate('lat', 'Latitude', id)}
                {coordinate('lng', 'Longitude', `${id}-lng`)}
            </div>
            <div className="flex items-center gap-2">
                <Button
                    type="button"
                    variant="outline"
                    disabled={disabled}
                    onClick={() => onChange({ lat: center[0], lng: center[1] })}
                >
                    Use the center
                </Button>
                <span className="text-sm text-muted-foreground">Zoom {zoom}</span>
            </div>
        </div>
    );
}
