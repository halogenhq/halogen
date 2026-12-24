import type { PhoneFormat } from '@halogenhq/core';
import { formatPhone, phoneUri } from '@halogenhq/core/phone';

// A phone number in `format`, with a link that calls it unless something around it has the click. A text that isn't a
// number shows as it is.
export function PhoneNumber({ value, format, linked }: { value: string; format: PhoneFormat; linked: boolean }) {
    const number = formatPhone(value, format);
    if (!number) return value;
    if (linked) return <bdi dir="ltr">{number}</bdi>;
    return (
        <a
            href={phoneUri(value)}
            className="relative hit-area rounded-sm underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
        >
            <bdi dir="ltr">{number}</bdi>
        </a>
    );
}
