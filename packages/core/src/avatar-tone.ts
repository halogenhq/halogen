// The surfaces of an avatar without a picture, whose text reads on each at 4.5:1 or more in both modes. A chart's color
// is mixed into the card rather than let through, as avatars overlap in a group.
const TONES = [
    'bg-primary text-primary-foreground',
    'bg-secondary text-secondary-foreground',
    'bg-[color-mix(in_srgb,var(--chart-2)_20%,var(--card))] text-foreground',
    'bg-[color-mix(in_srgb,var(--chart-3)_20%,var(--card))] text-foreground',
    'bg-[color-mix(in_srgb,var(--chart-4)_20%,var(--card))] text-foreground',
];

// The classes of the avatar of a person by this name, the same wherever they show.
/** @internal */
export function avatarClass(name: string): string {
    return TONES[avatarTone(name)];
}

// A panel may name its user with more in brackets, such as their role, so what a name ends with in them doesn't count.
// Names differ by a few letters, so the polynomial hash of the bytes takes the finalizer of MurmurHash3, which spreads
// them over the tones.
export function avatarTone(name: string): number {
    const person = name.normalize('NFC').replace(/\s*\([^()]*\)\s*$/, '');
    let hash = 0;
    for (const byte of new TextEncoder().encode(person.trim().toLowerCase())) {
        hash = (Math.imul(hash, 31) + byte) | 0;
    }
    hash = Math.imul(hash ^ (hash >>> 16), 0x85ebca6b);
    hash = Math.imul(hash ^ (hash >>> 13), 0xc2b2ae35);
    return ((hash ^ (hash >>> 16)) >>> 0) % TONES.length;
}
