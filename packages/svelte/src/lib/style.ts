// The `style` attribute of the custom properties that core gives an element.
export function styleOf(properties: Record<string, string>): string {
    return Object.entries(properties)
        .map(([name, value]) => `${name}: ${value}`)
        .join('; ');
}
