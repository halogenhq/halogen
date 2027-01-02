import { endSession, errorMessage, isUnauthenticated, requestJson } from '@halogenhq/core';
import { Button, Input, toast, type CustomPage } from '@halogenhq/react';
import { router } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';
import type { ScanToShipProps } from '../scan-to-ship.schema';

const ScanToShip: CustomPage<ScanToShipProps> = ({ props }) => {
    const [number, setNumber] = useState('');

    async function ship(event: FormEvent) {
        event.preventDefault();
        try {
            const { message } = await requestJson<{ message: string }>({
                method: 'post',
                url: props.shipUrl,
                data: { number },
            });
            setNumber('');
            void toast({ status: 'success', title: message });
            router.reload({ only: ['props'] });
        } catch (failure) {
            if (isUnauthenticated(failure)) return endSession(failure);
            void toast({ status: 'danger', title: errorMessage(failure) ?? 'The order didn’t ship. Scan it again.' });
        }
    }

    return (
        <>
            <form className="flex gap-2" onSubmit={ship}>
                <Input
                    aria-label="Order number"
                    autoFocus
                    value={number}
                    onChange={(event) => setNumber(event.currentTarget.value)}
                />
                <Button type="submit">Ship</Button>
            </form>
            <ul>
                {props.shipped.map((order) => (
                    <li key={order.number}>{order.number}</li>
                ))}
            </ul>
        </>
    );
};

ScanToShip.layout = ({ title, maxContentWidth }) => ({
    title,
    maxContentWidth,
    breadcrumbs: [{ title }],
});

export default ScanToShip;
