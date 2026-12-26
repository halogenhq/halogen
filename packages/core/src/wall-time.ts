// The wall time that the clocks of `zone`, or else the browser's, show at the instant `at`, as `2026-03-04T09:30:00`.
export function wallTime(at: number, zone?: string): string {
    const format = new Intl.DateTimeFormat('en-US', {
        timeZone: zone,
        hourCycle: 'h23',
        year: 'numeric',
        month: '2-digit',
        day: '2-digit',
        hour: '2-digit',
        minute: '2-digit',
        second: '2-digit',
    });
    const parts = Object.fromEntries(format.formatToParts(at).map((part) => [part.type, part.value]));
    return `${parts.year.padStart(4, '0')}-${parts.month}-${parts.day}T${parts.hour}:${parts.minute}:${parts.second}`;
}

function zoneOffset(at: number, zone?: string): number {
    const second = Math.floor(at / 1000) * 1000;
    return Date.parse(`${wallTime(second, zone)}Z`) - second;
}

// The instant when the clocks of `zone`, or else the browser's, show the wall time `wall`. The offset is read again at
// the instant first found, so that a wall time across a daylight saving change lands on the zone's offset there.
export function instant(wall: string, zone?: string): number {
    const asUtc = Date.parse(`${wall}Z`);
    if (Number.isNaN(asUtc)) return Number.NaN;
    return asUtc - zoneOffset(asUtc - zoneOffset(asUtc, zone), zone);
}
