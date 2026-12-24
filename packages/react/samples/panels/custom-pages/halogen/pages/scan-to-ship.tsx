import type { CustomPage } from '@halogenhq/react';
import type { ScanToShipProps } from '../scan-to-ship.schema';

const ScanToShip: CustomPage<ScanToShipProps> = ({ props }) => (
    <ul>
        {props.shipped.map((order) => (
            <li key={order.number}>{order.number}</li>
        ))}
    </ul>
);

ScanToShip.layout = ({ title, maxContentWidth }) => ({
    title,
    maxContentWidth,
    breadcrumbs: [{ title }],
});

export default ScanToShip;
