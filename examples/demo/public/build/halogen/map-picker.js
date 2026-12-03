import { createElement as h } from 'react';

const input =
    'h-9 w-full min-w-0 rounded-md border border-input bg-transparent px-3 text-sm shadow-xs outline-none disabled:opacity-50';
const button = 'h-9 rounded-md border border-input px-3 text-sm font-medium hover:bg-muted disabled:opacity-50';

/**
 * The control of the meetup form's location: its latitude and longitude, which it writes as `{ lat, lng }`, and a
 * button that goes back to the center that the server's `MapPickerProps` give, at their zoom.
 *
 * @param {import('@halogenhq/react').CustomFieldProps<import('../../../resources/js/halogen/map-picker.gen').MapPickerProps>} props
 */
export default function MapPicker({ component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled }) {
    const { center, zoom } = component.props;
    const point = value && typeof value === 'object' && !Array.isArray(value) ? value : null;
    const write = (key, text) => {
        const number = text === '' ? null : Number(text);
        onChange({ lat: point?.lat ?? null, lng: point?.lng ?? null, [key]: number });
    };
    const coordinate = (key, label, controlId) =>
        h('input', {
            id: controlId,
            type: 'number',
            step: 'any',
            className: input,
            'aria-label': label,
            'aria-describedby': ariaDescribedBy,
            'aria-invalid': !!error,
            value: point?.[key] ?? '',
            disabled,
            onBlur,
            onChange: (event) => write(key, event.target.value),
        });

    return h(
        'div',
        { className: 'flex flex-col gap-2', 'data-map-picker': '' },
        h(
            'div',
            { className: 'grid grid-cols-2 gap-2' },
            coordinate('lat', 'Latitude', id),
            coordinate('lng', 'Longitude', `${id}-lng`),
        ),
        h(
            'div',
            { className: 'flex items-center gap-2' },
            h(
                'button',
                {
                    type: 'button',
                    className: button,
                    disabled,
                    onClick: () => onChange({ lat: center[0], lng: center[1] }),
                },
                'Use the center',
            ),
            h('span', { className: 'text-sm text-muted-foreground' }, `Zoom ${zoom}`),
        ),
    );
}
